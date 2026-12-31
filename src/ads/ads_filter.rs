//! Decides which trade ads are worth an alert.
//!
//! An ad passes when:
//! 1. It asks for an item you want ads for. For each item you don't have,
//!    you need one worth the same to give instead.
//! 2. It doesn't ask for adds, and the win isn't too good to be true.
//! 3. If you get a bigger item, upgrades are on for what you give, and you
//!    don't lose too much.
//! 4. Otherwise you make at least the profit you set for what you give.

use std::cmp::Reverse;
use std::collections::HashMap;
use serde_json::Value;
use super::ads_feed::{AdSide, TradeAd};
use crate::offer::{Offer, OfferItem, ReplacedItem, robux_after_tax};
use crate::rolimons::{ItemValues, read_trend};

const NAME_INDEX: usize = 0;
const RAP_INDEX: usize = 2;
const RATED_VALUE_INDEX: usize = 3;
const VALUE_INDEX: usize = 4;
const PROJECTED_INDEX: usize = 7;
const ADDS_TAG: u64 = 10;
const SAME_SIZE_PERCENT: i64 = 95;
const MAX_SWAP_EXTRA_ROBUX: i64 = 1000;
const MAX_UPGRADE_LOSS_PERCENT: i64 = 10;

pub struct WantedItem {
    pub count: usize,
    pub minimum_profit: Option<i64>,
    pub wants_upgrades: bool,
}

pub struct Deal {
    pub give: Offer,
    pub get: Offer,
    pub other_names: Vec<String>,
}

fn read_item(item_id: u64, values: &ItemValues) -> Option<OfferItem> {
    let item_values = values.get(&item_id.to_string())?;
    let read_number = |index: usize| item_values.get(index).and_then(Value::as_i64);

    Some(OfferItem {
        id: item_id,
        is_bundle: false,
        name: item_values.get(NAME_INDEX)?.as_str()?.to_string(),
        rap: read_number(RAP_INDEX)?,
        value: read_number(VALUE_INDEX)?,
        is_projected: read_number(PROJECTED_INDEX) == Some(1),
        trend: read_trend(item_values),
        replaces: None,
    })
}

fn read_items(item_ids: &[u64], values: &ItemValues) -> Option<Vec<OfferItem>> {
    item_ids
        .iter()
        .map(|item_id| read_item(*item_id, values))
        .collect()
}

fn read_offer(side: &AdSide, values: &ItemValues) -> Option<Offer> {
    let mut items = read_items(&side.items, values)?;
    for item in &mut items {
        if item.is_projected {
            item.value = 0;
        }
    }

    Some(Offer {
        items,
        robux: side.robux,
        robux_worth: robux_after_tax(side.robux),
    })
}

fn find_yours(asked_items: &[OfferItem], wanted_items: &HashMap<u64, WantedItem>) -> Vec<bool> {
    let mut used_counts: HashMap<u64, usize> = HashMap::new();

    asked_items
        .iter()
        .map(|item| {
            let used_count = used_counts.entry(item.id).or_default();
            *used_count += 1;

            wanted_items
                .get(&item.id)
                .is_some_and(|wanted_item| *used_count <= wanted_item.count)
        })
        .collect()
}

fn list_mixes(item_count: usize) -> impl Iterator<Item = Vec<usize>> {
    // Each number is one mix: its binary digits say which items are in it.
    (1..1_usize << item_count).map(move |mix| {
        (0..item_count)
            .filter(|position| mix >> position & 1 == 1)
            .collect()
    })
}

// They often list items they would take any of. The mix worth the closest to
// their offer is most likely what they really want. In a tie they want more
// items, because people ask for too much more often than they offer too much.
fn find_likely_mix(
    asked_items: &[OfferItem],
    is_yours: &[bool],
    offered_value: i64,
) -> Option<Vec<usize>> {
    list_mixes(asked_items.len())
        .filter(|mix| mix.iter().any(|position| is_yours[*position]))
        .min_by_key(|mix| {
            let mix_value: i64 = mix
                .iter()
                .map(|position| asked_items[*position].value)
                .sum();
            let needs_others = mix.iter().any(|position| !is_yours[*position]);
            (
                (offered_value - mix_value).abs(),
                Reverse(mix_value),
                needs_others,
            )
        })
}

// Only an item without a value may be worth a bit more, because its RAP is
// never an exact match.
fn find_max_extra(item_id: u64, values: &ItemValues) -> i64 {
    let has_value = values
        .get(&item_id.to_string())
        .and_then(|item_values| item_values.get(RATED_VALUE_INDEX)?.as_i64())
        .is_some_and(|value| value > 0);

    if has_value { 0 } else { MAX_SWAP_EXTRA_ROBUX }
}

fn find_swap(
    missing_item: &OfferItem,
    used_ids: &[u64],
    wanted_items: &HashMap<u64, WantedItem>,
    values: &ItemValues,
) -> Option<OfferItem> {
    let mut unused_ids: Vec<u64> = wanted_items
        .keys()
        .copied()
        .filter(|item_id| !used_ids.contains(item_id))
        .collect();
    unused_ids.sort();

    let mut swap = unused_ids
        .into_iter()
        .filter_map(|item_id| read_item(item_id, values))
        .find(|item| {
            let extra = item.value - missing_item.value;
            (0..=find_max_extra(item.id, values)).contains(&extra)
        })?;
    swap.replaces = Some(ReplacedItem {
        id: missing_item.id,
        name: missing_item.name.clone(),
    });

    Some(swap)
}

fn find_biggest_value(items: &[OfferItem]) -> i64 {
    items
        .iter()
        .map(|item| item.value)
        .max()
        .unwrap_or_default()
}

fn is_upgrade(give: &Offer, get: &Offer) -> bool {
    find_biggest_value(&get.items) * SAME_SIZE_PERCENT > find_biggest_value(&give.items) * 100
}

fn is_wanted(
    give: &Offer,
    get: &Offer,
    wanted_items: &HashMap<u64, WantedItem>,
    max_win_percent: Option<i64>,
) -> bool {
    let give_value = give.total_value();
    let profit = get.total_value() - give_value;
    let mut wants = give
        .items
        .iter()
        .filter_map(|item| wanted_items.get(&item.id));
    if max_win_percent.is_some_and(|percent| profit * 100 > give_value * percent) {
        return false;
    }
    if is_upgrade(give, get) {
        return wants.all(|wanted_item| wanted_item.wants_upgrades)
            && profit * 100 >= -give_value * MAX_UPGRADE_LOSS_PERCENT;
    }

    let minimum_profit: Option<i64> = wants.map(|wanted_item| wanted_item.minimum_profit).sum();

    minimum_profit.is_some_and(|minimum_profit| profit >= minimum_profit)
}

pub fn find_deal(
    ad: &TradeAd,
    wanted_items: &HashMap<u64, WantedItem>,
    values: &ItemValues,
    max_win_percent: Option<i64>,
) -> Option<Deal> {
    if ad.request.tags.contains(&ADDS_TAG) || ad.offer.items.is_empty() {
        return None;
    }

    let get = read_offer(&ad.offer, values)?;
    let asked_items = read_items(&ad.request.items, values)?;
    let is_yours = find_yours(&asked_items, wanted_items);
    let likely_mix = find_likely_mix(&asked_items, &is_yours, get.total_value())?;

    let mut used_ids = ad.offer.items.clone();
    for position in &likely_mix {
        if is_yours[*position] {
            used_ids.push(asked_items[*position].id);
        }
    }

    let mut give_items = Vec::new();
    let mut other_names = Vec::new();
    for (position, item) in asked_items.into_iter().enumerate() {
        if !likely_mix.contains(&position) {
            other_names.push(item.name);
        } else if is_yours[position] {
            give_items.push(item);
        } else {
            let swap = find_swap(&item, &used_ids, wanted_items, values)?;
            used_ids.push(swap.id);
            give_items.push(swap);
        }
    }
    let give = Offer {
        items: give_items,
        robux: 0,
        robux_worth: 0,
    };

    if !is_wanted(&give, &get, wanted_items, max_win_percent) {
        return None;
    }

    Some(Deal {
        give,
        get,
        other_names,
    })
}

#[cfg(test)]
#[path = "tests/ads_filter.rs"]
mod tests;
