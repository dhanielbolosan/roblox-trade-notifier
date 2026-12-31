//! Alerts you about a trade that the browser extension noticed.
//!
//! Your phone is told first through Bark. Discord gets the full card as a log.

use std::error::Error;
use serde::Deserialize;
use worker::{Date, DateInit, SqlStorage, console_error, console_log};
use super::trades_details::TradeDetails;
use super::trades_message::{TradeAlert, TradeMessage, build_message, describe_trade};
use super::trades_offer::read_offer;
use super::trades_store::TradeStore;
use crate::bark::{Bark, Notification};
use crate::discord::Webhook;
use crate::offer::{find_gain, robux_after_tax};
use crate::rolimons::fetch_item_values;
use crate::trade_card::{TradeCard, draw_trade_card, fetch_images};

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
                text: &describe_trade(message),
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
        let give = read_offer(give, &values, give.robux).ok_or("Roblox sent an unknown item")?;
        let get = read_offer(get, &values, robux_after_tax(get.robux))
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
            label: alert.label(),
            label_color: alert.color(),
            username: &username,
            give: &give,
            get: &get,
            is_get_first: false,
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
