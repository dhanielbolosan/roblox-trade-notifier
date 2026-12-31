//! Alerts you about a trade that the browser extension noticed.
//!
//! Your phone is told first through Bark. Discord gets the full card as a log.

use std::collections::HashMap;
use std::error::Error;
use serde::Deserialize;
use worker::{Date, DateInit, SqlStorage, console_error, console_log};
use super::trades_card::{HEADSHOT, TradeCard, draw_trade_card, image_name};
use super::trades_details::TradeDetails;
use super::trades_message::{TradeAlert, TradeMessage, build_message, describe_values};
use super::trades_offer::{Offer, find_gain, robux_after_tax};
use super::trades_store::TradeStore;
use crate::bark::{Bark, Notification};
use crate::discord::Webhook;
use crate::roblox;
use crate::rolimons::fetch_item_values;

const DISCORD_URL: &str = "https://discord.com/app";

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TradeReport {
    alert: TradeAlert,
    trade_id: u64,
    partner_id: u64,
    expiration: Option<String>,
    details: TradeDetails,
}

impl TradeReport {
    pub fn is_completed(&self) -> bool {
        self.alert == TradeAlert::Completed
    }

    pub fn given_names(&self) -> Vec<String> {
        let (give, _) = self.details.offers(self.partner_id);

        give.items
            .iter()
            .map(|item| item.item_name.clone())
            .collect()
    }

    pub fn received_item_ids(&self) -> Vec<u64> {
        let (_, get) = self.details.offers(self.partner_id);

        get.items
            .iter()
            .filter(|item| !item.is_bundle())
            .filter_map(|item| item.item_target.target_id.parse().ok())
            .collect()
    }
}

pub struct Notifier<'database> {
    store: TradeStore<'database>,
    webhook: Webhook,
    bark: Bark,
}

async fn fetch_images(
    partner_id: u64,
    offers: [&Offer; 2],
) -> Result<HashMap<String, Vec<u8>>, Box<dyn Error>> {
    let mut images = HashMap::new();
    images.insert(
        HEADSHOT.to_string(),
        roblox::fetch_headshot(partner_id).await.unwrap_or_default(),
    );

    for is_bundle in [false, true] {
        let items = offers
            .iter()
            .flat_map(|offer| &offer.items)
            .filter(|item| item.is_bundle == is_bundle);
        let item_names: HashMap<u64, String> =
            items.map(|item| (item.id, image_name(item))).collect();
        let item_ids: Vec<u64> = item_names.keys().copied().collect();

        let mut thumbnails = roblox::fetch_small_thumbnails(&item_ids, is_bundle)
            .await
            .unwrap_or_default();
        for (item_id, name) in item_names {
            images.insert(name, thumbnails.remove(&item_id).unwrap_or_default());
        }
    }

    Ok(images)
}

impl Notifier<'_> {
    pub fn new(database: &SqlStorage, webhook: Webhook, bark: Bark) -> Notifier<'_> {
        Notifier {
            store: TradeStore::new(database),
            webhook,
            bark,
        }
    }

    async fn notify_phone(&self, message: &TradeMessage<'_>) -> Result<(), Box<dyn Error>> {
        let channel_url = self
            .webhook
            .fetch_channel_url()
            .await
            .unwrap_or(DISCORD_URL.to_string());

        self.bark
            .send(&Notification {
                title: &message.alert.title(),
                text: &describe_values(message),
                link: &channel_url,
            })
            .await
    }

    pub async fn send_alert(&self, report: TradeReport) -> Result<(), Box<dyn Error>> {
        let TradeReport {
            alert, partner_id, ..
        } = report;
        let trade_id = &report.trade_id.to_string();
        let expires_at = report
            .expiration
            .map(|expiration| Date::new(DateInit::String(expiration)).as_millis() / 1000);

        let values = fetch_item_values().await?;
        let (give, get) = report.details.offers(partner_id);
        let username = get.user.name.clone();
        let give = Offer::read(give, &values, give.robux).ok_or("Roblox sent an unknown item")?;
        let get = Offer::read(get, &values, robux_after_tax(get.robux))
            .ok_or("Roblox sent an unknown item")?;
        let message = TradeMessage {
            alert,
            username: &username,
            partner_id,
            give_value: give.total_value(),
            get_value: get.total_value(),
            gain_percent: find_gain(&give, &get).percent,
            expires_at,
        };

        // The phone goes first because drawing the card takes a while.
        // Saving it right away stops a repeat when Discord fails and is tried again.
        if !self.store.has_phone_alert(trade_id)? {
            match self.notify_phone(&message).await {
                Ok(()) => self.store.save_phone_alert(trade_id)?,
                Err(error) => console_error!("Bark failed: {error}"),
            }
        }

        let images = fetch_images(partner_id, [&give, &get]).await?;
        let card = TradeCard {
            alert,
            username: &username,
            give: &give,
            get: &get,
        };
        let picture = draw_trade_card(&card, images)?;
        self.webhook
            .send_silently(&build_message(&message), &picture)
            .await?;
        self.store.forget_phone_alert(trade_id)?;
        console_log!("Trade alert: {}", alert.label());

        Ok(())
    }
}
