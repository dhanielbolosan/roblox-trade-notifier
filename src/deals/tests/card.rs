//! Tests for `card.rs`. Run them with `cargo test`.

use super::*;

#[test]
fn formats_thousands() {
    assert_eq!(format_robux(999), "999");
    assert_eq!(format_robux(4999), "4,999");
    assert_eq!(format_robux(1234567), "1,234,567");
}

#[test]
fn shortens_like_the_mockup() {
    assert_eq!(shorten_number(999), "999");
    assert_eq!(shorten_number(4923), "4.9K");
    assert_eq!(shorten_number(6000), "6K");
    assert_eq!(shorten_number(1234567), "1.23M");
}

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
