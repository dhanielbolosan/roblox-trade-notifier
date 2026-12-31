//! Tests for `tracker.rs`. Run them with `cargo test`.

use super::*;
use crate::deals::tracking::rules::Trend;

fn sent_deal() -> SentDeal {
    SentDeal {
        message_id: "1".to_string(),
        price: 750,
        rap: 1000,
        deal_percent: 25,
        compared_to: CompareTo::Value,
        listed_at: 0,
    }
}

#[test]
fn never_repeats_the_same_deal() {
    let sent_deal = sent_deal();

    assert_eq!(compare_deal(None, 750, Some(25)), DealChange::New);
    assert_eq!(compare_deal(None, 900, None), DealChange::Nothing);
    assert_eq!(
        compare_deal(Some(&sent_deal), 750, Some(25)),
        DealChange::Nothing
    );
    assert_eq!(
        compare_deal(Some(&sent_deal), 750, None),
        DealChange::Nothing
    );
    assert_eq!(
        compare_deal(Some(&sent_deal), 749, Some(25)),
        DealChange::Cheaper
    );
    assert_eq!(
        compare_deal(Some(&sent_deal), 500, Some(50)),
        DealChange::BetterTier
    );
    assert_eq!(
        compare_deal(Some(&sent_deal), 780, Some(22)),
        DealChange::Ended
    );
    assert_eq!(compare_deal(Some(&sent_deal), -1, None), DealChange::Ended);
}

#[test]
fn a_rap_update_after_the_deal_ends_means_sold() {
    let ended_deal = EndedDeal {
        item_key: "1:1".to_string(),
        deal: sent_deal(),
        ended_at: 100,
    };
    let mut item = Item {
        id: 1,
        is_bundle: false,
        name: "Test Hat".to_string(),
        price: 900,
        rap: 1000,
        value: None,
        trend: Trend::Other,
        is_projected: false,
        price_changed_at: 100,
        rap_changed_at: 50,
    };

    assert!(!is_sold(&ended_deal, &item));

    item.rap_changed_at = 130;
    assert!(is_sold(&ended_deal, &item));
}
