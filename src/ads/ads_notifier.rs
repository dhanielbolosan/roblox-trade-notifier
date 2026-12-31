//! Checks the newest trade ads every minute and sends the alerts.
//!
//! Your phone is told first through Bark. Discord gets the full card as a log.

use std::collections::HashMap;
use std::error::Error;
use worker::{Date, SqlStorage, console_error, console_log};
use super::FEATURE;
use super::ads_feed::{TradeAd, fetch_recent_ads};
use super::ads_filter::{Deal, WantedItem, find_deal};
use super::ads_message::{
    AD_COLOR, AD_LABEL, build_message, build_phone_text, build_phone_title, build_player_ads_url,
};
use super::ads_settings::Settings;
use super::ads_store::AdStore;
use crate::bark::{Bark, Notification};
use crate::database::{load_settings, save_settings};
use crate::discord::Webhook;
use crate::items::{OwnedItem, list_owned_items};
use crate::rolimons::ItemValues;
use crate::trade_card::{TradeCard, draw_trade_card, fetch_images};

// Cloudflare limits the requests of one check. The rest wait for the next one.
const MAX_ALERTS_PER_CHECK: usize = 3;

pub struct Notifier<'database> {
    database: &'database SqlStorage,
    store: AdStore<'database>,
    webhook: Webhook,
    bark: Bark,
}

fn find_wanted_items(owned_items: &[OwnedItem], settings: &Settings) -> HashMap<u64, WantedItem> {
    owned_items
        .iter()
        .filter(|item| !item.is_muted && item.tradable_count > 0 && settings.is_on(item.id))
        .map(|item| {
            let wanted_item = WantedItem {
                count: item.tradable_count,
                minimum_profit: settings.minimum_profits.get(&item.id).copied(),
                wants_upgrades: settings.upgrade_ids.contains(&item.id),
            };
            (item.id, wanted_item)
        })
        .collect()
}

fn join_ids(item_ids: impl Iterator<Item = u64>) -> String {
    let mut item_ids: Vec<String> = item_ids.map(|item_id| item_id.to_string()).collect();
    item_ids.sort();

    item_ids.join(",")
}

fn build_person_key(ad: &TradeAd, deal: &Deal) -> String {
    let give_ids = deal.give.items.iter().map(|item| item.id);

    format!("{}:{}", ad.player_id, join_ids(give_ids))
}

fn build_ad_key(ad: &TradeAd) -> String {
    format!(
        "{}:{}+{}>{}",
        ad.player_id,
        join_ids(ad.offer.items.iter().copied()),
        ad.offer.robux,
        join_ids(ad.request.items.iter().copied())
    )
}

impl Notifier<'_> {
    pub fn new(database: &SqlStorage, webhook: Webhook, bark: Bark) -> Notifier<'_> {
        Notifier {
            database,
            store: AdStore::new(database),
            webhook,
            bark,
        }
    }

    fn load_wanted_items(
        &self,
        settings: &mut Settings,
    ) -> Result<HashMap<u64, WantedItem>, Box<dyn Error>> {
        let owned_items = list_owned_items(self.database)?;
        if !settings.is_enabled || owned_items.is_empty() {
            return Ok(HashMap::new());
        }

        settings.keep_only(|item_id| owned_items.iter().any(|item| item.id == item_id));
        save_settings(self.database, FEATURE, settings)?;

        Ok(find_wanted_items(&owned_items, settings))
    }

    async fn log_to_discord(&self, ad: &TradeAd, deal: &Deal) -> Result<(), Box<dyn Error>> {
        let images = fetch_images(ad.player_id, [&deal.give, &deal.get]).await?;
        let card = TradeCard {
            label: AD_LABEL,
            label_color: AD_COLOR,
            username: &ad.username,
            give: &deal.give,
            get: &deal.get,
            is_get_first: true,
        };
        let picture = draw_trade_card(&card, images)?;
        self.webhook
            .send_silently(&build_message(ad, deal), &picture)
            .await?;

        Ok(())
    }

    pub async fn check(&self, values: &ItemValues) -> Result<(), Box<dyn Error>> {
        let mut settings: Settings = load_settings(self.database, FEATURE)?;
        let wanted_items = self.load_wanted_items(&mut settings)?;
        if wanted_items.is_empty() {
            return Ok(());
        }

        let now = (Date::now().as_millis() / 1000) as i64;
        self.store.forget_old_alerts(now)?;

        let mut alert_count = 0;
        for ad in fetch_recent_ads().await? {
            let Some(deal) = find_deal(&ad, &wanted_items, values, settings.max_win_percent) else {
                continue;
            };
            let person_key = build_person_key(&ad, &deal);
            let ad_key = build_ad_key(&ad);
            if self.store.has_alert(&ad_key)? || self.store.has_alert_today(&person_key, now)? {
                continue;
            }

            self.bark
                .send(&Notification {
                    title: &build_phone_title(&deal),
                    text: &build_phone_text(&deal),
                    link: &build_player_ads_url(ad.player_id),
                })
                .await?;
            self.store.save_alert(&person_key, now)?;
            self.store.save_alert(&ad_key, now)?;
            if let Err(error) = self.log_to_discord(&ad, &deal).await {
                console_error!("Couldn't log a trade ad: {error}");
            }
            console_log!("Trade ad alert");

            alert_count += 1;
            if alert_count == MAX_ALERTS_PER_CHECK {
                break;
            }
        }

        Ok(())
    }
}

#[cfg(test)]
#[path = "tests/ads_notifier.rs"]
mod tests;
