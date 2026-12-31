//! Tests for `card.rs`. Run them with `cargo test`.

use super::*;
use crate::rolimons::Trend;

#[test]
fn splits_only_long_names_at_a_space() {
    assert_eq!(split_name("Oak Avenger"), ("Oak Avenger", ""));
    assert_eq!(
        split_name("Ceremonial Guard of the Archduke of the Federation"),
        ("Ceremonial Guard of the Archduke of", "the Federation")
    );
}

#[test]
fn draws_flagged_items_with_special_characters() {
    let item = Item {
        id: 1,
        is_bundle: false,
        name: "Ceremonial Guard & <Archduke> of the Federation 123".to_string(),
        price: 7980,
        rap: 15959,
        value: None,
        trend: Trend::Unstable,
        is_projected: false,
        price_changed_at: 0,
        rap_changed_at: 0,
    };
    let card = DealCard {
        item: &item,
        price: 7980,
        rap: 15959,
        deal_percent: 50,
        compared_to: CompareTo::Rap,
        has_budget: false,
    };

    let picture = draw_deal_card(&card, Vec::new()).unwrap();

    assert!(picture.starts_with(b"\x89PNG"));
}
