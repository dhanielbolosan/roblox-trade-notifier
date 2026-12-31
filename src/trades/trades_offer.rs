//! What each side of a trade is worth, and how much you gain.

use serde_json::Value;
use crate::rolimons::{ItemValues, Trend, read_trend};
use super::trades_details::{ReceivedItem, ReceivedOffer};

const NAME_INDEX: usize = 0;
const VALUE_INDEX: usize = 4;
const PROJECTED_INDEX: usize = 7;
// Roblox keeps 30% of the Robux you get. Robux you give costs the full amount.
const PERCENT_AFTER_TAX: i64 = 70;

pub struct OfferItem {
    pub id: u64,
    pub is_bundle: bool,
    pub name: String,
    pub rap: i64,
    pub value: i64,
    pub is_projected: bool,
    pub trend: Trend,
}

pub struct Offer {
    pub items: Vec<OfferItem>,
    pub robux: i64,
    pub robux_worth: i64,
}

pub struct Gain {
    pub robux: i64,
    pub percent: f64,
}

pub fn robux_after_tax(robux: i64) -> i64 {
    (robux * PERCENT_AFTER_TAX + 50) / 100
}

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
    })
}

impl Offer {
    pub fn read(offer: &ReceivedOffer, values: &ItemValues, robux_worth: i64) -> Option<Offer> {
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

    pub fn total_rap(&self) -> i64 {
        self.items.iter().map(|item| item.rap).sum()
    }

    pub fn total_value(&self) -> i64 {
        let items_value: i64 = self.items.iter().map(|item| item.value).sum();

        items_value + self.robux_worth
    }
}

pub fn find_gain(give: &Offer, get: &Offer) -> Gain {
    let robux = get.total_value() - give.total_value();

    Gain {
        robux,
        percent: robux as f64 / give.total_value() as f64 * 100.0,
    }
}

#[cfg(test)]
#[path = "tests/trades_offer.rs"]
mod tests;
