//! Tests for `trades_offer.rs`. Run them with `cargo test`.

use super::*;
use crate::offer::{find_gain, robux_after_tax};
use crate::rolimons::Trend;
use crate::trades::trades_details::TradeDetails;

const DETAILS: &str = r#"{
    "status": "Open",
    "participantAOffer": {"user": {"id": 1, "name": "Me"}, "robux": 100, "items": [
        {"itemTarget": {"itemType": "Asset", "targetId": "5"}, "itemName": "Hat", "recentAveragePrice": 900}
    ]},
    "participantBOffer": {"user": {"id": 2, "name": "Partner"}, "robux": 1000, "items": [
        {"itemTarget": {"itemType": "Bundle", "targetId": "77"}, "itemName": "Face", "recentAveragePrice": 300},
        {"itemTarget": {"itemType": "Asset", "targetId": "8"}, "itemName": "New Hat", "recentAveragePrice": 50}
    ]}
}"#;

fn read_offers(partner_id: u64) -> (Offer, Offer) {
    let details: TradeDetails = serde_json::from_str(DETAILS).unwrap();
    let values: ItemValues = serde_json::from_str(
        r#"{"5":["Hat","H",900,1000,1000,1,0,1,-1,-1,1],"6":["Face","",300,-1,400,-1,-1,-1,-1,-1,1]}"#,
    )
    .unwrap();
    let (give, get) = details.offers(partner_id);

    (
        read_offer(give, &values, give.robux).unwrap(),
        read_offer(get, &values, robux_after_tax(get.robux)).unwrap(),
    )
}

#[test]
fn finds_your_side_no_matter_the_order() {
    assert_eq!(read_offers(2).0.items[0].name, "Hat");
    assert_eq!(read_offers(1).1.items[0].name, "Hat");
}

#[test]
fn matches_bundles_by_name_and_uses_rap_for_unknown_items() {
    let (give, get) = read_offers(2);

    assert!(give.items[0].is_projected && give.items[0].trend == Trend::Lowering);
    assert_eq!((get.items[0].id, get.items[0].value), (77, 400));
    assert_eq!(get.items[1].value, 50);
}

#[test]
fn taxes_only_the_robux_you_get() {
    let (give, get) = read_offers(2);
    let gain = find_gain(&give, &get);

    assert_eq!((give.total_rap(), give.total_value()), (900, 1100));
    assert_eq!((get.total_rap(), get.total_value()), (350, 1150));
    assert_eq!(gain.robux, 50);
    assert!((gain.percent - 4.545).abs() < 0.001);
}
