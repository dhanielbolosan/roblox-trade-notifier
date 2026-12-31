//! Tests for the SQL in `ads_store.rs`. Run them with `cargo test`.
//!
//! Cloudflare's database only exists on Cloudflare, so these use normal SQLite.

use rusqlite::Connection;
use super::*;
use crate::database::CREATE_TABLES;

#[test]
fn an_alert_is_remembered_until_it_is_old() {
    let connection = Connection::open_in_memory().unwrap();
    connection.execute_batch(CREATE_TABLES).unwrap();
    let has_alert_since = |since: i64| {
        let mut query = connection.prepare(FIND_ALERT).unwrap();
        query.exists(("7:1", since)).unwrap()
    };
    let has_alert = || has_alert_since(0);

    assert!(!has_alert());
    connection.execute(SAVE_ALERT, ("7:1", 100)).unwrap();
    connection.execute(FORGET_OLD_ALERTS, [99]).unwrap();
    assert!(has_alert() && has_alert_since(99) && !has_alert_since(100));
    connection.execute(FORGET_OLD_ALERTS, [100]).unwrap();
    assert!(!has_alert());
}
