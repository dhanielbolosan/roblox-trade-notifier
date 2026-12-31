//! Remembers the ads you were told about.
//!
//! One person asking for the same items alerts you once a day, and the exact
//! same ad never alerts you again.

use std::time::Duration;
use worker::{Result, SqlStorage};

const DAY: Duration = Duration::from_secs(24 * 60 * 60);
const MEMORY: Duration = Duration::from_secs(90 * 24 * 60 * 60);
const FIND_ALERT: &str = "SELECT alert_key FROM ad_alerts WHERE alert_key = ? AND alerted_at > ?";
const SAVE_ALERT: &str = "INSERT OR REPLACE INTO ad_alerts (alert_key, alerted_at) VALUES (?, ?)";
const FORGET_OLD_ALERTS: &str = "DELETE FROM ad_alerts WHERE alerted_at <= ?";

pub struct AdStore<'database> {
    database: &'database SqlStorage,
}

impl AdStore<'_> {
    pub fn new(database: &SqlStorage) -> AdStore<'_> {
        AdStore { database }
    }

    fn has_alert_since(&self, alert_key: &str, since: i64) -> Result<bool> {
        let mut rows = self
            .database
            .exec(FIND_ALERT, vec![alert_key.into(), since.into()])?
            .raw();

        Ok(rows.next().is_some())
    }

    pub fn has_alert(&self, alert_key: &str) -> Result<bool> {
        self.has_alert_since(alert_key, 0)
    }

    pub fn has_alert_today(&self, alert_key: &str, now: i64) -> Result<bool> {
        self.has_alert_since(alert_key, now - DAY.as_secs() as i64)
    }

    pub fn save_alert(&self, alert_key: &str, now: i64) -> Result<()> {
        self.database
            .exec(SAVE_ALERT, vec![alert_key.into(), now.into()])?;

        Ok(())
    }

    pub fn forget_old_alerts(&self, now: i64) -> Result<()> {
        let oldest_kept = now - MEMORY.as_secs() as i64;
        self.database
            .exec(FORGET_OLD_ALERTS, vec![oldest_kept.into()])?;

        Ok(())
    }
}

#[cfg(test)]
#[path = "tests/ads_store.rs"]
mod tests;
