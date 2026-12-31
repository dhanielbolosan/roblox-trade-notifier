//! Saves every deal alert in the database.
//!
//! Active deals are used to avoid repeats, even after a restart.
//! Gone and sold deals stay as history.

use std::collections::HashMap;
use serde::Deserialize;
use worker::{Result, SqlStorage};
use super::tracker::{EndedDeal, SentDeal};
use crate::deals::deals_settings::CompareTo;

const MAX_SECONDS_WAITING_FOR_SALE: i64 = 120;

const FIND_ACTIVE: &str = "SELECT * FROM deals WHERE status = 'active'";
const FIND_WAITING_FOR_SALE: &str = "SELECT * FROM deals WHERE status = 'gone' AND noticed_at >= ?";
const SAVE_ACTIVE: &str = "INSERT OR REPLACE INTO deals
    (message_id, item_key, item_name, price, rap, deal_percent, compared_to, listed_at)
    VALUES (?, ?, ?, ?, ?, ?, ?, ?)";
const UPDATE_RAP: &str = "UPDATE deals SET rap = ? WHERE message_id = ?";
const MARK_GONE: &str =
    "UPDATE deals SET status = 'gone', ended_at = ?, noticed_at = ? WHERE message_id = ?";
const MARK_SOLD: &str = "UPDATE deals SET status = 'sold' WHERE message_id = ?";
const REMOVE: &str = "DELETE FROM deals WHERE message_id = ?";
const FIND_PHONE_ALERT: &str =
    "SELECT listed_at FROM phone_alerts WHERE item_key = ? AND listed_at = ?";
const SAVE_PHONE_ALERT: &str =
    "INSERT OR REPLACE INTO phone_alerts (item_key, listed_at) VALUES (?, ?)";

#[derive(Deserialize)]
struct DealRow {
    message_id: String,
    item_key: String,
    price: i64,
    rap: i64,
    deal_percent: i64,
    compared_to: CompareTo,
    listed_at: i64,
    ended_at: Option<i64>,
}

#[derive(Deserialize)]
struct PhoneAlertRow {
    listed_at: i64,
}

pub struct DealStore {
    database: SqlStorage,
}

fn comparison_name(compare_to: CompareTo) -> &'static str {
    match compare_to {
        CompareTo::Value => "value",
        CompareTo::Rap => "rap",
    }
}

fn read_deal(row: DealRow) -> (String, SentDeal) {
    let deal = SentDeal {
        message_id: row.message_id,
        price: row.price,
        rap: row.rap,
        deal_percent: row.deal_percent,
        compared_to: row.compared_to,
        listed_at: row.listed_at,
    };

    (row.item_key, deal)
}

impl DealStore {
    pub fn new(database: SqlStorage) -> DealStore {
        DealStore { database }
    }

    pub fn active_deals(&self) -> Result<HashMap<String, SentDeal>> {
        let rows: Vec<DealRow> = self.database.exec(FIND_ACTIVE, None)?.to_array()?;

        Ok(rows.into_iter().map(read_deal).collect())
    }

    pub fn deals_waiting_for_sale(&self, now: i64) -> Result<Vec<EndedDeal>> {
        let oldest_notice = now - MAX_SECONDS_WAITING_FOR_SALE;
        let rows: Vec<DealRow> = self
            .database
            .exec(FIND_WAITING_FOR_SALE, vec![oldest_notice.into()])?
            .to_array()?;

        let ended_deals = rows
            .into_iter()
            .filter_map(|row| {
                let ended_at = row.ended_at?;
                let (item_key, deal) = read_deal(row);
                Some(EndedDeal {
                    item_key,
                    deal,
                    ended_at,
                })
            })
            .collect();

        Ok(ended_deals)
    }

    pub fn save_active(&self, item_key: &str, item_name: &str, deal: &SentDeal) -> Result<()> {
        self.database.exec(
            SAVE_ACTIVE,
            vec![
                deal.message_id.as_str().into(),
                item_key.into(),
                item_name.into(),
                deal.price.into(),
                deal.rap.into(),
                deal.deal_percent.into(),
                comparison_name(deal.compared_to).into(),
                deal.listed_at.into(),
            ],
        )?;

        Ok(())
    }

    pub fn update_rap(&self, message_id: &str, rap: i64) -> Result<()> {
        self.database
            .exec(UPDATE_RAP, vec![rap.into(), message_id.into()])?;

        Ok(())
    }

    pub fn mark_gone(&self, message_id: &str, ended_at: i64, noticed_at: i64) -> Result<()> {
        self.database.exec(
            MARK_GONE,
            vec![ended_at.into(), noticed_at.into(), message_id.into()],
        )?;

        Ok(())
    }

    pub fn mark_sold(&self, message_id: &str) -> Result<()> {
        self.database.exec(MARK_SOLD, vec![message_id.into()])?;

        Ok(())
    }

    pub fn remove(&self, message_id: &str) -> Result<()> {
        self.database.exec(REMOVE, vec![message_id.into()])?;

        Ok(())
    }

    pub fn has_phone_alert(&self, item_key: &str, listed_at: i64) -> Result<bool> {
        let rows: Vec<PhoneAlertRow> = self
            .database
            .exec(FIND_PHONE_ALERT, vec![item_key.into(), listed_at.into()])?
            .to_array()?;

        Ok(rows.iter().any(|row| row.listed_at == listed_at))
    }

    pub fn save_phone_alert(&self, item_key: &str, listed_at: i64) -> Result<()> {
        self.database
            .exec(SAVE_PHONE_ALERT, vec![item_key.into(), listed_at.into()])?;

        Ok(())
    }
}

#[cfg(test)]
#[path = "../tests/store.rs"]
mod tests;
