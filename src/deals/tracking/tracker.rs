//! Works out what happened to a deal since the last check.
//!
//! A deal can be new, cheaper, in a better color tier, gone or sold.

use super::rules::{Item, deal_tier};
use crate::deals::deals_settings::CompareTo;

pub struct SentDeal {
    pub message_id: String,
    pub price: i64,
    pub rap: i64,
    pub deal_percent: i64,
    pub compared_to: CompareTo,
    pub listed_at: i64,
}

pub struct EndedDeal {
    pub item_key: String,
    pub deal: SentDeal,
    pub ended_at: i64,
}

#[derive(Debug, PartialEq)]
pub enum DealChange {
    Nothing,
    New,
    Cheaper,
    BetterTier,
    Ended,
}

pub fn compare_deal(
    sent_deal: Option<&SentDeal>,
    price: i64,
    deal_percent: Option<i64>,
) -> DealChange {
    match (sent_deal, deal_percent) {
        (None, Some(_)) => DealChange::New,
        (None, None) => DealChange::Nothing,
        (Some(sent_deal), _) if price <= 0 || price > sent_deal.price => DealChange::Ended,
        (Some(sent_deal), Some(deal_percent)) if price < sent_deal.price => {
            if deal_tier(deal_percent) == deal_tier(sent_deal.deal_percent) {
                DealChange::Cheaper
            } else {
                DealChange::BetterTier
            }
        }
        _ => DealChange::Nothing,
    }
}

pub fn is_sold(ended_deal: &EndedDeal, item: &Item) -> bool {
    let has_rap_changed = item.rap != ended_deal.deal.rap;
    let has_rap_update = item.rap_changed_at > ended_deal.ended_at;

    has_rap_changed || has_rap_update
}

#[cfg(test)]
#[path = "../tests/tracker.rs"]
mod tests;
