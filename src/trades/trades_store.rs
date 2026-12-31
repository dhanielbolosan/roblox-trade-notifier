//! Remembers which trades your phone was told about.
//!
//! If Discord fails, the extension sends the trade again. This keeps your
//! phone from ringing twice for it.

use worker::{Result, SqlStorage};

const FIND_PHONE_ALERT: &str = "SELECT trade_id FROM trade_phone_alerts WHERE trade_id = ?";
const SAVE_PHONE_ALERT: &str = "INSERT OR REPLACE INTO trade_phone_alerts (trade_id) VALUES (?)";
const FORGET_PHONE_ALERT: &str = "DELETE FROM trade_phone_alerts WHERE trade_id = ?";

pub struct TradeStore<'database> {
    database: &'database SqlStorage,
}

impl TradeStore<'_> {
    pub fn new(database: &SqlStorage) -> TradeStore<'_> {
        TradeStore { database }
    }

    pub fn has_phone_alert(&self, trade_id: &str) -> Result<bool> {
        let mut rows = self
            .database
            .exec(FIND_PHONE_ALERT, vec![trade_id.into()])?
            .raw();

        Ok(rows.next().is_some())
    }

    pub fn save_phone_alert(&self, trade_id: &str) -> Result<()> {
        self.database
            .exec(SAVE_PHONE_ALERT, vec![trade_id.into()])?;

        Ok(())
    }

    pub fn forget_phone_alert(&self, trade_id: &str) -> Result<()> {
        self.database
            .exec(FORGET_PHONE_ALERT, vec![trade_id.into()])?;

        Ok(())
    }
}

#[cfg(test)]
#[path = "tests/trades_store.rs"]
mod tests;
