//! Tests for `rules.rs`. Run them with `cargo test`.

use super::*;

fn deal_percent(
    price: i64,
    budget: Option<i64>,
    change: fn(&mut Item, &mut Settings),
) -> Option<i64> {
    let mut item = Item {
        id: 1,
        is_bundle: false,
        name: "Test Hat".to_string(),
        price,
        rap: 5000,
        value: Some(10000),
        trend: Trend::Other,
        is_projected: false,
        price_changed_at: 0,
        rap_changed_at: 0,
    };
    let mut settings = Settings {
        minimum_deal_percent: 10,
        skip_lowering: true,
        ..Settings::default()
    };

    change(&mut item, &mut settings);

    find_deal_percent(&item, &settings, budget)
}

#[test]
fn applies_minimum_percent_and_budget() {
    assert_eq!(deal_percent(9000, None, |_, _| {}), Some(10));
    assert_eq!(deal_percent(9100, None, |_, _| {}), None);
    assert_eq!(deal_percent(8000, Some(8000), |_, _| {}), Some(20));
    assert_eq!(deal_percent(8000, Some(7999), |_, _| {}), None);
    assert_eq!(deal_percent(-1, None, |_, _| {}), None);
}

#[test]
fn skips_flagged_items_only_when_enabled() {
    assert_eq!(
        deal_percent(8000, None, |item, _| item.is_projected = true),
        None
    );
    assert_eq!(
        deal_percent(8000, None, |item, _| item.trend = Trend::Lowering),
        None
    );
    assert_eq!(
        deal_percent(8000, None, |item, _| item.trend = Trend::Unstable),
        Some(20)
    );

    let allow_projected = |item: &mut Item, settings: &mut Settings| {
        item.is_projected = true;
        settings.skip_projected = false;
    };
    assert_eq!(deal_percent(8000, None, allow_projected), Some(20));
}

#[test]
fn compares_to_rap_when_chosen_or_without_a_value() {
    assert_eq!(
        deal_percent(4000, None, |item, settings| {
            item.value = None;
            settings.valued_only = false;
        }),
        Some(20)
    );
    assert_eq!(
        deal_percent(4000, None, |_, settings| settings.compare_to =
            CompareTo::Rap),
        Some(20)
    );
}

#[test]
fn matches_rolimons_tiers() {
    assert_eq!(deal_tier(19), DealTier::Poor);
    assert_eq!(deal_tier(20), DealTier::Uncommon);
    assert_eq!(deal_tier(30), DealTier::Rare);
    assert_eq!(deal_tier(49), DealTier::Epic);
    assert_eq!(deal_tier(50), DealTier::Legendary);
}

#[test]
fn finds_no_deals_when_turned_off() {
    assert_eq!(
        deal_percent(5000, None, |_, settings| settings.is_enabled = false),
        None
    );
}

#[test]
fn skips_cheap_items_and_items_without_a_value() {
    let set_minimum = |_: &mut Item, settings: &mut Settings| settings.minimum_price = 5000;

    assert_eq!(deal_percent(5000, None, set_minimum), Some(50));
    assert_eq!(deal_percent(4999, None, set_minimum), None);
    assert_eq!(deal_percent(4000, None, |item, _| item.value = None), None);
}
