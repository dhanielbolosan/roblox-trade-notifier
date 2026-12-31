//! Tests for `ads_notifier.rs`. Run them with `cargo test`.

use std::collections::{BTreeMap, BTreeSet};
use super::*;

#[test]
fn only_items_you_turned_on_and_can_trade_are_wanted() {
    let build_item = |id: u64, tradable_count: usize, is_muted: bool| OwnedItem {
        id,
        name: "Hat".to_string(),
        tradable_count,
        is_muted,
    };
    let owned_items = [
        build_item(1, 2, false),
        build_item(2, 1, true),
        build_item(3, 0, false),
        build_item(4, 1, false),
        build_item(5, 1, false),
    ];
    let settings = Settings {
        is_enabled: true,
        max_win_percent: None,
        minimum_profits: BTreeMap::from([(1, 500), (2, 0), (3, 0)]),
        upgrade_ids: BTreeSet::from([5]),
    };

    let wanted_items = find_wanted_items(&owned_items, &settings);

    assert_eq!(wanted_items.len(), 2);
    assert_eq!(wanted_items[&1].count, 2);
    assert_eq!(wanted_items[&1].minimum_profit, Some(500));
    assert_eq!(wanted_items[&5].minimum_profit, None);
    assert!(wanted_items[&5].wants_upgrades && !wanted_items[&1].wants_upgrades);
}
