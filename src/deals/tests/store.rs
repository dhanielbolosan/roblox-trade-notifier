//! Tests for the SQL in `store.rs`. Run them with `cargo test`.
//!
//! Cloudflare's database only exists on Cloudflare, so these use normal SQLite.

use rusqlite::{Connection, params};
use super::*;
use crate::database::CREATE_TABLES;

fn test_database() -> Connection {
    let connection = Connection::open_in_memory().unwrap();
    connection.execute_batch(CREATE_TABLES).unwrap();

    connection
}

fn save_deal(connection: &Connection, price: i64) {
    let deal = params!["100", "1:5", "Hat", price, 1000, 25, "rap", 50];
    connection.execute(SAVE_ACTIVE, deal).unwrap();
}

#[test]
fn a_cheaper_price_replaces_the_active_deal() {
    let connection = test_database();

    save_deal(&connection, 750);
    save_deal(&connection, 740);
    connection.execute(UPDATE_RAP, params![990, "100"]).unwrap();

    let deal: (i64, i64, String) = connection
        .query_one(FIND_ACTIVE, [], |row| {
            Ok((row.get("price")?, row.get("rap")?, row.get("compared_to")?))
        })
        .unwrap();
    assert_eq!(deal, (740, 990, "rap".to_string()));
}

#[test]
fn ended_deals_wait_for_a_sale_then_stay_as_history() {
    let connection = test_database();
    let is_waiting = |oldest_notice: i64| {
        let mut query = connection.prepare(FIND_WAITING_FOR_SALE).unwrap();
        query.exists([oldest_notice]).unwrap()
    };
    save_deal(&connection, 750);

    connection
        .execute(MARK_GONE, params![200, 205, "100"])
        .unwrap();
    assert!(!connection.prepare(FIND_ACTIVE).unwrap().exists([]).unwrap());
    assert!(is_waiting(180));
    assert!(!is_waiting(280));

    connection.execute(MARK_SOLD, ["100"]).unwrap();
    assert!(!is_waiting(180));

    let saved_deal: (String, i64) = connection
        .query_one("SELECT status, ended_at FROM deals", [], |row| {
            Ok((row.get(0)?, row.get(1)?))
        })
        .unwrap();
    assert_eq!(saved_deal, ("sold".to_string(), 200));
}

#[test]
fn a_phone_alert_is_remembered_until_the_item_is_listed_again() {
    let connection = test_database();
    let has_alert = |listed_at: i64| {
        let mut query = connection.prepare(FIND_PHONE_ALERT).unwrap();
        query.exists(params!["1:5", listed_at]).unwrap()
    };

    connection
        .execute(SAVE_PHONE_ALERT, params!["1:5", 50])
        .unwrap();
    assert!(has_alert(50));
    assert!(!has_alert(90));

    connection
        .execute(SAVE_PHONE_ALERT, params!["1:5", 90])
        .unwrap();
    assert!(has_alert(90));
}
