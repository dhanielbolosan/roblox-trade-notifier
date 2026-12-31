//! Tests for `ads_filter.rs`. Run them with `cargo test`.

use super::*;

const EARS: u64 = 1;
const SCOUT: u64 = 2;
const CROWN: u64 = 3;
const SMALL: u64 = 4;
const TINY: u64 = 5;
const PROJECTED: u64 = 6;
const BAR: u64 = 7;
const OTHER_EARS: u64 = 8;
const NEON: u64 = 9;
const HORN: u64 = 10;
const CAP: u64 = 11;
const GEM: u64 = 12;
const CHEAPER_GEM: u64 = 13;
const FEDORA: u64 = 14;

fn build_values() -> ItemValues {
    serde_json::from_str(
        r#"{
            "1": ["Ears", "", 33000, 35000, 35000, 4, 2, -1, -1, -1, 1],
            "2": ["Scout", "", 21000, -1, 21000, -1, -1, -1, -1, -1, 1],
            "3": ["Crown", "", 38000, 42000, 42000, 4, 2, -1, -1, -1, 1],
            "4": ["Small", "", 13000, 13000, 13000, 4, 2, -1, -1, -1, 1],
            "5": ["Tiny", "", 1000, -1, 1000, -1, -1, -1, -1, -1, 1],
            "6": ["Fake", "", 9000, -1, 9000, -1, -1, 1, -1, -1, 1],
            "7": ["Bar", "", 12000, 12000, 12000, 4, 2, -1, -1, -1, 1],
            "8": ["Other Ears", "", 35000, 35000, 35000, 4, 2, -1, -1, -1, 1],
            "9": ["Neon", "", 9000, 10000, 10000, 4, 2, -1, -1, -1, 1],
            "10": ["Horn", "", 42000, 42500, 42500, 4, 2, -1, -1, -1, 1],
            "11": ["Cap", "", 40000, 40200, 40200, 4, 2, -1, -1, -1, 1],
            "12": ["Gem", "", 9900, 10000, 10000, 4, 2, -1, -1, -1, 1],
            "13": ["Cheaper Gem", "", 9500, 9500, 9500, 4, 2, -1, -1, -1, 1],
            "14": ["Fedora", "", 13000, 14000, 14000, 4, 2, -1, -1, -1, 1]
        }"#,
    )
    .unwrap()
}

fn find(offer: &[u64], robux: i64, request: &[u64], tags: &[u64]) -> Option<Deal> {
    find_with_limit(offer, robux, request, tags, Some(20))
}

fn find_with_limit(
    offer: &[u64],
    robux: i64,
    request: &[u64],
    tags: &[u64],
    max_win_percent: Option<i64>,
) -> Option<Deal> {
    let ad = serde_json::json!([
        1, 90, 7, "Player",
        { "items": offer, "robux": robux },
        { "items": request, "tags": tags }
    ]);
    let wanted_item = |minimum_profit: Option<i64>, wants_upgrades: bool| WantedItem {
        count: 1,
        minimum_profit,
        wants_upgrades,
    };
    let wanted_items = HashMap::from([
        (EARS, wanted_item(Some(3000), true)),
        (SCOUT, wanted_item(Some(-1000), false)),
        (NEON, wanted_item(None, true)),
    ]);

    find_deal(
        &serde_json::from_value(ad).unwrap(),
        &wanted_items,
        &build_values(),
        max_win_percent,
    )
}

#[test]
fn accepts_small_items_for_a_big_one() {
    let deal = find(&[SMALL, SMALL, SMALL], 0, &[EARS], &[]).unwrap();

    assert_eq!(deal.give.total_value(), 35000);
    assert_eq!(deal.get.total_value(), 39000);
}

#[test]
fn needs_your_minimum_profit_after_tax() {
    assert!(find(&[SMALL, SMALL, TINY], 14_000, &[EARS], &[]).is_none());
    assert!(find(&[SMALL, SMALL, TINY], 16_000, &[EARS], &[]).is_some());
}

#[test]
fn drops_ads_that_want_adds() {
    assert!(find(&[SMALL, SMALL, SMALL], 0, &[EARS], &[1, 10]).is_none());
}

#[test]
fn accepts_upgrades_for_items_that_want_them() {
    assert!(find(&[CROWN], 0, &[EARS], &[]).is_some());
    assert!(find(&[CROWN], 0, &[EARS, NEON], &[]).is_some());
    assert!(find(&[SMALL], 0, &[NEON], &[]).is_none());
    assert!(find(&[BAR], 0, &[NEON], &[]).is_some());
    assert!(find(&[OTHER_EARS], 0, &[SCOUT, NEON], &[]).is_none());
}

#[test]
fn drops_losses_over_the_limit_and_items_with_downgrades_off() {
    assert!(find(&[CAP], 0, &[EARS, NEON], &[]).is_none());
    assert!(find(&[TINY, TINY, TINY], 11_000, &[NEON], &[]).is_none());
}

#[test]
fn drops_wins_that_are_too_good() {
    assert!(find(&[HORN], 0, &[EARS], &[]).is_none());
    assert!(find(&[SMALL, SMALL, SMALL, SMALL], 0, &[EARS], &[]).is_none());
}

#[test]
fn accepts_a_small_win_or_loss_one_for_one() {
    assert!(find(&[SMALL, TINY], 9_000, &[SCOUT], &[]).is_some());
    assert!(find(&[SMALL, TINY], 8_000, &[SCOUT], &[]).is_none());
    assert!(find(&[CROWN], 0, &[SCOUT], &[]).is_none());
}

#[test]
fn projected_items_are_worth_nothing() {
    assert!(find(&[SMALL, SMALL, PROJECTED, TINY], 0, &[EARS], &[]).is_none());
}

#[test]
fn tells_any_of_these_from_all_of_these() {
    let any_of_these = find(&[SMALL, SMALL, SMALL], 0, &[OTHER_EARS, EARS], &[]).unwrap();
    assert_eq!(any_of_these.other_names, ["Other Ears"]);
    assert_eq!(any_of_these.give.items[0].name, "Ears");

    assert!(find(&[SMALL, SMALL, SMALL, TINY], 9_000, &[EARS, BAR], &[]).is_none());
    assert!(find(&[OTHER_EARS, SMALL, SMALL, SMALL], 0, &[EARS, EARS], &[]).is_none());
}

#[test]
fn a_tie_means_they_want_all_of_these() {
    assert!(find(&[CROWN], 0, &[EARS], &[]).is_some());
    assert!(find(&[CROWN], 0, &[EARS, FEDORA], &[]).is_none());
}

#[test]
fn ignores_ads_that_name_nothing_of_yours() {
    assert!(find(&[SMALL, SMALL, SMALL], 0, &[], &[1]).is_none());
    assert!(find(&[SMALL, SMALL, SMALL], 0, &[OTHER_EARS], &[]).is_none());
}

#[test]
fn the_win_limit_can_change_or_be_off() {
    assert!(find_with_limit(&[HORN], 0, &[EARS], &[], Some(30)).is_some());
    assert!(find_with_limit(&[HORN, HORN], 0, &[EARS], &[], None).is_some());
}

#[test]
fn swaps_a_missing_item_for_one_of_yours_worth_the_same() {
    let deal = find(&[CROWN], 0, &[EARS, GEM], &[]).unwrap();
    let swap = &deal.give.items[1];
    assert_eq!((deal.give.items.len(), swap.id), (2, NEON));
    assert_eq!(swap.replaces.as_ref().unwrap().name, "Gem");

    assert!(find(&[CROWN], 0, &[EARS, CHEAPER_GEM], &[]).is_none());
    assert!(find(&[NEON, OTHER_EARS], 0, &[EARS, GEM], &[]).is_none());
}

#[test]
fn only_items_without_a_value_may_be_worth_a_bit_more() {
    let find_scout_swap = |value: i64| {
        let missing_item = OfferItem {
            value,
            ..read_item(EARS, &build_values()).unwrap()
        };
        let scout = WantedItem {
            count: 1,
            minimum_profit: None,
            wants_upgrades: true,
        };
        find_swap(
            &missing_item,
            &[],
            &HashMap::from([(SCOUT, scout)]),
            &build_values(),
        )
    };

    assert!(find_scout_swap(21000).is_some() && find_scout_swap(20000).is_some());
    assert!(find_scout_swap(19999).is_none() && find_scout_swap(21001).is_none());
}
