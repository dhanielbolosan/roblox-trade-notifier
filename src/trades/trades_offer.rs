//! Reads both sides of a trade that Roblox describes, and adds Rolimon's values.

use serde_json::Value;
use super::trades_details::{ReceivedItem, ReceivedOffer};
use crate::offer::{Offer, OfferItem};
use crate::rolimons::{ItemValues, read_trend};

const NAME_INDEX: usize = 0;
const VALUE_INDEX: usize = 4;
const PROJECTED_INDEX: usize = 7;

fn find_values<'values>(
    item: &ReceivedItem,
    values: &'values ItemValues,
) -> Option<&'values Vec<Value>> {
    if !item.is_bundle() {
        return values.get(&item.item_target.target_id);
    }

    // Rolimon's lists some faces under a different ID than Roblox, so match the name.
    values.values().find(|item_values| {
        item_values.get(NAME_INDEX).and_then(Value::as_str) == Some(&item.item_name)
    })
}

fn read_item(item: &ReceivedItem, values: &ItemValues) -> Option<OfferItem> {
    let item_values = find_values(item, values).map_or(&[][..], Vec::as_slice);
    let read_number = |index: usize| item_values.get(index).and_then(Value::as_i64);

    Some(OfferItem {
        id: item.item_target.target_id.parse().ok()?,
        is_bundle: item.is_bundle(),
        name: item.item_name.clone(),
        rap: item.recent_average_price,
        value: read_number(VALUE_INDEX).unwrap_or(item.recent_average_price),
        is_projected: read_number(PROJECTED_INDEX) == Some(1),
        trend: read_trend(item_values),
        replaces: None,
    })
}

pub fn read_offer(offer: &ReceivedOffer, values: &ItemValues, robux_worth: i64) -> Option<Offer> {
    let items: Option<Vec<OfferItem>> = offer
        .items
        .iter()
        .map(|item| read_item(item, values))
        .collect();

    Some(Offer {
        items: items?,
        robux: offer.robux,
        robux_worth,
    })
}

#[cfg(test)]
#[path = "tests/trades_offer.rs"]
mod tests;
