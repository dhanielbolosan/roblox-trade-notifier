//! Runs the deal alerts from start to finish.
//!
//! It checks every item, asks the other files what changed,
//! then sends a new alert or updates one that was already sent.

use std::collections::HashMap;
use std::error::Error;
use std::time::Duration;
use serde_json::Value;
use worker::{Date, SqlStorage, console_error, console_log};
use super::alerts::card::{DealCard, draw_deal_card};
use super::alerts::message::{DealMessage, DealStatus, build_message};
use super::FEATURE;
use super::deals_settings::{Settings, read_budget};
use super::tracking::feed;
use super::tracking::rules::{Item, choose_comparison, find_deal_percent};
use super::tracking::store::DealStore;
use super::tracking::tracker::{DealChange, SentDeal, compare_deal, is_sold};
use crate::bark::{Bark, Notification};
use crate::database::load_settings;
use crate::discord::Webhook;
use crate::picture::format_robux;
use crate::roblox;

const REFRESH_INTERVAL: Duration = Duration::from_secs(600);
// Cloudflare allows 50 web requests per check, and one deal can take 5.
const MAX_CHANGES_PER_CHECK: usize = 8;

pub struct Notifier {
    settings: Settings,
    budget: Option<i64>,
    database: SqlStorage,
    webhook: Webhook,
    bark: Bark,
    roblox_cookie: Option<String>,
    store: DealStore,
    items: HashMap<String, Item>,
    refreshed_at: i64,
}

fn build_deal_message(
    item: &Item,
    deal: &SentDeal,
    status: DealStatus,
    ended_at: Option<i64>,
) -> Value {
    build_message(&DealMessage {
        item,
        deal_percent: deal.deal_percent,
        status,
        listed_at: deal.listed_at,
        ended_at,
    })
}

fn new_sent_deal(item: &Item, deal_percent: i64, settings: &Settings) -> SentDeal {
    SentDeal {
        message_id: String::new(),
        price: item.price,
        rap: item.rap,
        deal_percent,
        compared_to: choose_comparison(item, settings),
        listed_at: item.price_changed_at,
    }
}

fn current_time() -> i64 {
    (Date::now().as_millis() / 1000) as i64
}

impl Notifier {
    pub async fn new(
        database: SqlStorage,
        webhook: Webhook,
        bark: Bark,
        roblox_cookie: Option<String>,
    ) -> Result<Notifier, Box<dyn Error>> {
        let settings: Settings = load_settings(&database, FEATURE)?;
        let budget = read_budget(&settings, roblox_cookie.as_deref()).await?;
        let items = feed::fetch_items().await?;
        console_log!("Watching {} items for deals", items.len());

        Ok(Notifier {
            settings,
            budget,
            store: DealStore::new(database.clone()),
            database,
            webhook,
            bark,
            roblox_cookie,
            items,
            refreshed_at: current_time(),
        })
    }

    async fn update_budget(&mut self) -> Result<(), Box<dyn Error>> {
        self.budget = read_budget(&self.settings, self.roblox_cookie.as_deref()).await?;

        Ok(())
    }

    async fn update_settings(&mut self) -> Result<(), Box<dyn Error>> {
        let settings: Settings = load_settings(&self.database, FEATURE)?;
        if settings == self.settings {
            return Ok(());
        }

        // The settings are kept only once the budget is read, so a failure is tried again.
        self.budget = read_budget(&settings, self.roblox_cookie.as_deref()).await?;
        self.settings = settings;
        console_log!("Using the new settings");

        Ok(())
    }

    async fn draw_picture(&self, item: &Item, deal: &SentDeal) -> Result<Vec<u8>, Box<dyn Error>> {
        let thumbnail = roblox::fetch_thumbnail(item.id, item.is_bundle)
            .await
            .unwrap_or_default();
        let card = DealCard {
            item,
            price: deal.price,
            rap: deal.rap,
            deal_percent: deal.deal_percent,
            compared_to: deal.compared_to,
            has_budget: self.budget.is_some(),
        };

        draw_deal_card(&card, thumbnail)
    }

    async fn notify_phone(&self, item: &Item, deal_percent: i64) -> Result<(), Box<dyn Error>> {
        let text = format!("{} Robux ({deal_percent}% off)", format_robux(item.price));

        self.bark
            .send(&Notification {
                title: item.name.trim(),
                text: &text,
                link: &roblox::build_item_url(item.id, item.is_bundle),
            })
            .await
    }

    async fn send_deal(
        &self,
        item_key: &str,
        item: &Item,
        deal_percent: i64,
    ) -> Result<(), Box<dyn Error>> {
        // This goes first because every second counts. Discord can catch up after.
        // Saving it right away stops a repeat when Discord fails and is tried again.
        let listed_at = item.price_changed_at;
        if !self.store.has_phone_alert(item_key, listed_at)? {
            match self.notify_phone(item, deal_percent).await {
                Ok(()) => self.store.save_phone_alert(item_key, listed_at)?,
                Err(error) => console_error!("Bark failed: {error}"),
            }
        }

        let mut deal = new_sent_deal(item, deal_percent, &self.settings);
        let message = build_deal_message(item, &deal, DealStatus::Active, None);
        let picture = self.draw_picture(item, &deal).await?;

        deal.message_id = self.webhook.send_silently(&message, &picture).await?;
        console_log!(
            "New deal: {} at {} ({deal_percent}%)",
            item.name,
            item.price
        );

        self.store.save_active(item_key, &item.name, &deal)?;

        Ok(())
    }

    async fn end_deal(&self, item: &Item, deal: &SentDeal) -> Result<(), Box<dyn Error>> {
        let ended_at = item.price_changed_at;
        let message = build_deal_message(item, deal, DealStatus::Gone, Some(ended_at));

        self.webhook.edit(&deal.message_id, &message).await?;
        console_log!("Deal gone: {} at {}", item.name, deal.price);

        self.store
            .mark_gone(&deal.message_id, ended_at, current_time())?;

        Ok(())
    }

    async fn update_cheaper_deal(
        &self,
        item_key: &str,
        item: &Item,
        sent_deal: &SentDeal,
        deal_percent: i64,
    ) -> Result<(), Box<dyn Error>> {
        let mut deal = new_sent_deal(item, deal_percent, &self.settings);
        deal.message_id = sent_deal.message_id.clone();

        let message = build_deal_message(item, &deal, DealStatus::Active, None);
        let picture = self.draw_picture(item, &deal).await?;

        self.webhook
            .edit_with_picture(&deal.message_id, &message, &picture)
            .await?;
        self.store.save_active(item_key, &item.name, &deal)?;

        Ok(())
    }

    async fn check_item(
        &self,
        item_key: &str,
        item: &Item,
        sent_deal: Option<&SentDeal>,
    ) -> Result<DealChange, Box<dyn Error>> {
        let deal_percent = find_deal_percent(item, &self.settings, self.budget);
        let change = compare_deal(sent_deal, item.price, deal_percent);

        if let Some(sent_deal) = sent_deal {
            match (&change, deal_percent) {
                (DealChange::Ended, _) => self.end_deal(item, sent_deal).await?,
                (DealChange::BetterTier, _) => {
                    self.webhook.delete(&sent_deal.message_id).await?;
                    self.store.remove(&sent_deal.message_id)?;
                }
                (DealChange::Cheaper, Some(deal_percent)) => {
                    self.update_cheaper_deal(item_key, item, sent_deal, deal_percent)
                        .await?;
                    return Ok(change);
                }
                _ => {
                    if item.rap != sent_deal.rap {
                        self.store.update_rap(&sent_deal.message_id, item.rap)?;
                    }
                    return Ok(change);
                }
            }
        }

        if let Some(deal_percent) = deal_percent {
            self.send_deal(item_key, item, deal_percent).await?;
        }

        Ok(change)
    }

    async fn check_items(&self) -> Result<(), Box<dyn Error>> {
        let active_deals = self.store.active_deals()?;

        let mut newest_last: Vec<(&String, &Item)> = self.items.iter().collect();
        newest_last.sort_by_key(|(_, item)| item.price_changed_at);

        let mut result = Ok(());
        let mut change_count = 0;
        for (item_key, item) in newest_last {
            let change = self
                .check_item(item_key, item, active_deals.get(item_key))
                .await;

            // One failed deal shouldn't hold back the others.
            match change {
                Ok(DealChange::Nothing) => {}
                Ok(_) => change_count += 1,
                Err(error) => {
                    console_error!("Couldn't update {}: {error}", item.name);
                    change_count += 1;
                    result = Err(error);
                }
            }
            if change_count == MAX_CHANGES_PER_CHECK {
                break;
            }
        }

        result
    }

    async fn check_ended_deals(&self) -> Result<(), Box<dyn Error>> {
        for ended_deal in self.store.deals_waiting_for_sale(current_time())? {
            let deal = &ended_deal.deal;
            let Some(item) = self.items.get(&ended_deal.item_key) else {
                continue;
            };

            if !is_sold(&ended_deal, item) {
                continue;
            }

            let ended_at = Some(ended_deal.ended_at);
            let message = build_deal_message(item, deal, DealStatus::Sold, ended_at);

            self.webhook.edit(&deal.message_id, &message).await?;
            console_log!("Deal sold: {} at {}", item.name, deal.price);

            self.store.mark_sold(&deal.message_id)?;
        }

        Ok(())
    }

    pub async fn check(&mut self) -> Result<(), Box<dyn Error>> {
        self.update_settings().await?;

        if current_time() - self.refreshed_at > REFRESH_INTERVAL.as_secs() as i64 {
            self.items = feed::fetch_items().await?;
            self.update_budget().await?;
            self.refreshed_at = current_time();
        }

        feed::apply_activity(&mut self.items, &feed::fetch_activity().await?);

        let ended_deals_result = self.check_ended_deals().await;
        self.check_items().await?;

        ended_deals_result
    }
}
