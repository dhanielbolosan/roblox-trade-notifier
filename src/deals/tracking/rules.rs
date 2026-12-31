//! The rules for what counts as a deal.
//!
//! An item is a deal when its price is far enough below its value (or RAP).
//! This file also skips items you don't want, such as projected ones,
//! and sorts deals into Rolimon's color tiers.

use crate::deals::deals_settings::{CompareTo, Settings};

#[derive(Clone, Copy, PartialEq)]
pub enum Trend {
    Lowering,
    Unstable,
    Other,
}

pub struct Item {
    pub id: u64,
    pub is_bundle: bool,
    pub name: String,
    pub price: i64,
    pub rap: i64,
    pub value: Option<i64>,
    pub trend: Trend,
    pub is_projected: bool,
    pub price_changed_at: i64,
    pub rap_changed_at: i64,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum DealTier {
    Poor,
    Uncommon,
    Rare,
    Epic,
    Legendary,
}

pub fn deal_tier(deal_percent: i64) -> DealTier {
    match deal_percent {
        50.. => DealTier::Legendary,
        40.. => DealTier::Epic,
        30.. => DealTier::Rare,
        20.. => DealTier::Uncommon,
        _ => DealTier::Poor,
    }
}

pub fn choose_comparison(item: &Item, settings: &Settings) -> CompareTo {
    if item.value.is_some() {
        settings.compare_to
    } else {
        CompareTo::Rap
    }
}

pub fn find_deal_percent(item: &Item, settings: &Settings, budget: Option<i64>) -> Option<i64> {
    let is_skipped = (settings.skip_projected && item.is_projected)
        || (settings.skip_lowering && item.trend == Trend::Lowering)
        || (settings.skip_unstable && item.trend == Trend::Unstable)
        || (settings.valued_only && item.value.is_none());
    let is_under_minimum = item.price < settings.minimum_price;
    let is_over_budget = budget.is_some_and(|budget| item.price > budget);

    if !settings.is_enabled || is_skipped || is_under_minimum || is_over_budget {
        return None;
    }

    let worth = match choose_comparison(item, settings) {
        CompareTo::Value => item.value?,
        CompareTo::Rap => item.rap,
    };

    if item.price <= 0 || worth <= 0 {
        return None;
    }

    let price_percent = (item.price as f64 / worth as f64 * 100.0).round() as i64;
    let deal_percent = 100 - price_percent;

    (deal_percent >= settings.minimum_deal_percent).then_some(deal_percent)
}

#[cfg(test)]
#[path = "../tests/rules.rs"]
mod tests;
