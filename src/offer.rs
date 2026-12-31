//! What each side of a trade is worth, and how much you gain.

use crate::picture::shorten_with_decimals;
use crate::rolimons::Trend;

// Roblox keeps 30% of the Robux you get. Robux you give costs the full amount.
const PERCENT_AFTER_TAX: i64 = 70;

pub struct ReplacedItem {
    pub id: u64,
    pub name: String,
}

pub struct OfferItem {
    pub id: u64,
    pub is_bundle: bool,
    pub name: String,
    pub rap: i64,
    pub value: i64,
    pub is_projected: bool,
    pub trend: Trend,
    pub replaces: Option<ReplacedItem>,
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

impl Offer {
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

pub fn describe_values(give_value: i64, get_value: i64, gain_percent: f64) -> String {
    format!(
        "{} v {} ({gain_percent:+.1}%)",
        shorten_with_decimals(give_value),
        shorten_with_decimals(get_value)
    )
}
