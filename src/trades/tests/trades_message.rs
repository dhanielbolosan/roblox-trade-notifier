//! Tests for `trades_message.rs`. Run them with `cargo test`.

use super::*;

fn build_test_message(alert: TradeAlert, expires_at: Option<u64>) -> Value {
    build_message(&TradeMessage {
        alert,
        username: "Some_Player",
        partner_id: 5,
        give_value: 95000,
        get_value: 100000,
        gain_percent: 5.26,
        expires_at,
    })
}

#[test]
fn starts_with_the_same_text_as_the_phone() {
    let message = build_test_message(TradeAlert::Inbound, Some(90));

    assert_eq!(message["content"], "Trade Inbound 95.00K v 100.00K (+5.3%)");
}

#[test]
fn says_who_did_what() {
    let countered = build_test_message(TradeAlert::Countered, Some(90));
    let expired = build_test_message(TradeAlert::Expired, None);

    assert_eq!(
        countered["embeds"][0]["description"],
        "@Some\\_Player countered your trade\n-# Expires <t:90:R>"
    );
    assert_eq!(
        expired["embeds"][0]["description"],
        "@Some\\_Player's trade with you expired"
    );
}
