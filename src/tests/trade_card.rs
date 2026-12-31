//! Tests for `trade_card.rs`. Run them with `cargo test`.

use super::*;
use crate::offer::ReplacedItem;
use crate::rolimons::Trend;

fn build_item(name: &str) -> OfferItem {
    OfferItem {
        id: 1,
        is_bundle: false,
        name: name.to_string(),
        rap: 40975,
        value: 45000,
        is_projected: true,
        trend: Trend::Other,
        replaces: Some(ReplacedItem {
            id: 2,
            name: "Other Hat".to_string(),
        }),
    }
}

#[test]
fn describes_gains_and_losses() {
    let gain = |robux: i64, percent: f64| describe_gain(&Gain { robux, percent });

    assert_eq!(gain(4500, 10.12), "+4.50K (+10.1%)");
    assert_eq!(gain(-300, -2.0), "-300 (-2.0%)");
}

#[test]
fn splits_names_into_two_short_lines() {
    let split = |name: &str| split_name(name);

    assert_eq!(split("Hat"), ("Hat".to_string(), String::new()));
    assert_eq!(
        split("Black Iron Commando of Doom"),
        ("Black Iron".to_string(), "Commando of D…".to_string())
    );
}

#[test]
fn draws_a_full_trade_with_special_characters() {
    let build_offer = |count: usize| Offer {
        items: (0..count)
            .map(|_| build_item("Hat & <Tie> of the Federation"))
            .collect(),
        robux: 8000,
        robux_worth: 5600,
    };
    let card = TradeCard {
        label: "Countered",
        label_color: 0xa16207,
        username: "Some_Player",
        give: &build_offer(1),
        get: &build_offer(4),
        is_get_first: true,
    };

    let picture = draw_trade_card(&card, HashMap::new()).unwrap();

    assert!(picture.starts_with(b"\x89PNG"));
}
