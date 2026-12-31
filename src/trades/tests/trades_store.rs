//! Tests for the SQL in `trades_store.rs`. Run them with `cargo test`.
//!
//! Cloudflare's database only exists on Cloudflare, so these use normal SQLite.

use rusqlite::Connection;
use super::*;
use crate::database::CREATE_TABLES;

#[test]
fn a_phone_alert_is_remembered_until_discord_gets_it() {
    let connection = Connection::open_in_memory().unwrap();
    connection.execute_batch(CREATE_TABLES).unwrap();
    let has_alert = || {
        let mut query = connection.prepare(FIND_PHONE_ALERT).unwrap();
        query.exists(["1"]).unwrap()
    };

    assert!(!has_alert());
    connection.execute(SAVE_PHONE_ALERT, ["1"]).unwrap();
    assert!(has_alert());
    connection.execute(FORGET_PHONE_ALERT, ["1"]).unwrap();
    assert!(!has_alert());
}
