//! Checks your items and sends the alerts.
//!
//! Your phone is told first through Bark. Discord gets a card as a log.

use std::error::Error;
use serde::Deserialize;
use worker::{Date, SqlStorage, console_error, console_log};
use super::FEATURE;
use super::items_inventory::fetch_copies;
use super::items_message::{build_message, build_rolimons_url};
use super::items_settings::Settings;
use super::items_snapshot::{ItemAlert, Snapshot};
use crate::bark::{Bark, Notification};
use crate::database::{load_settings, save_settings};
use crate::discord::Webhook;
use crate::roblox;
use crate::rolimons::{ItemValues, fetch_item_values};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SaleReport {
    name: String,
    robux_after_tax: i64,
}

pub struct Notifier<'database> {
    database: &'database SqlStorage,
    webhook: Webhook,
    bark: Bark,
}

pub fn note_trade(
    database: &SqlStorage,
    given_names: &[String],
    received_item_ids: &[u64],
) -> Result<(), Box<dyn Error>> {
    let mut snapshot = Snapshot::load(database)?;

    for name in given_names {
        snapshot.explain_departure(name);
    }
    snapshot.received_item_ids.extend(received_item_ids);

    snapshot.save(database)
}

impl Notifier<'_> {
    pub fn new(database: &SqlStorage, webhook: Webhook, bark: Bark) -> Notifier<'_> {
        Notifier {
            database,
            webhook,
            bark,
        }
    }

    async fn log_to_discord(&self, alert: &ItemAlert) -> Result<(), Box<dyn Error>> {
        let thumbnail = roblox::fetch_thumbnail(alert.item_id, false).await?;
        self.webhook
            .send_silently(&build_message(alert), &thumbnail)
            .await?;

        Ok(())
    }

    async fn send_waiting_alerts(&self) -> Result<(), Box<dyn Error>> {
        loop {
            let mut snapshot = Snapshot::load(self.database)?;
            if snapshot.waiting_alerts.is_empty() {
                return Ok(());
            }
            // It's taken out first, so a sale reported meanwhile can't send it twice.
            let alert = snapshot.waiting_alerts.remove(0);
            snapshot.save(self.database)?;

            let notification = Notification {
                title: &alert.name,
                text: &alert.text,
                link: &build_rolimons_url(alert.item_id),
            };
            if let Err(error) = self.bark.send(&notification).await {
                let mut snapshot = Snapshot::load(self.database)?;
                snapshot.waiting_alerts.insert(0, alert);
                snapshot.save(self.database)?;
                return Err(error);
            }
            if let Err(error) = self.log_to_discord(&alert).await {
                console_error!("Couldn't log an item alert: {error}");
            }
            console_log!("Item alert: {}", alert.name);
        }
    }

    pub async fn check(&self, user_id: &str) -> Result<ItemValues, Box<dyn Error>> {
        let old_snapshot = Snapshot::load(self.database)?;
        let copies = fetch_copies(self.database, user_id, &old_snapshot).await?;
        let values = fetch_item_values().await?;

        // It's loaded again because a sale could be reported during the requests.
        let mut snapshot = Snapshot::load(self.database)?;
        let mut settings: Settings = load_settings(self.database, FEATURE)?;
        let now = (Date::now().as_millis() / 1000) as i64;
        snapshot
            .received_item_ids
            .retain(|item_id| !old_snapshot.received_item_ids.contains(item_id));
        snapshot.update(copies, &values, &settings, now);
        settings.forget_old_mutes(&snapshot);
        snapshot.save(self.database)?;
        save_settings(self.database, FEATURE, &settings)?;
        self.send_waiting_alerts().await?;

        Ok(values)
    }

    pub async fn send_sale(&self, sale: SaleReport) -> Result<(), Box<dyn Error>> {
        let settings: Settings = load_settings(self.database, FEATURE)?;
        let mut snapshot = Snapshot::load(self.database)?;
        snapshot.record_sale(&sale.name, sale.robux_after_tax, &settings);
        snapshot.save(self.database)?;

        // A failed alert stays in the snapshot, and the next check sends it.
        if let Err(error) = self.send_waiting_alerts().await {
            console_error!("Couldn't send a sale alert: {error}");
        }

        Ok(())
    }
}
