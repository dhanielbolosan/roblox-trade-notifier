//! Chooses the title, times, color and buttons of a deal alert.

use serde_json::Value;
use crate::deals::tracking::rules::{DealTier, Item, deal_tier};
use crate::discord::build_alert;
use crate::roblox::build_item_url;

const LEGENDARY_COLOR: u32 = 0xdb9e1c;
const EPIC_COLOR: u32 = 0xac00e6;
const RARE_COLOR: u32 = 0x008ec1;
const UNCOMMON_COLOR: u32 = 0x00aa4c;
const POOR_COLOR: u32 = 0x7a8288;
const SOLD_COLOR: u32 = 0xf23f43;
const GONE_COLOR: u32 = 0x4e5058;

#[derive(Clone, Copy, PartialEq)]
pub enum DealStatus {
    Active,
    Gone,
    Sold,
}

pub struct DealMessage<'item> {
    pub item: &'item Item,
    pub deal_percent: i64,
    pub status: DealStatus,
    pub listed_at: i64,
    pub ended_at: Option<i64>,
}

fn message_color(message: &DealMessage) -> u32 {
    match message.status {
        DealStatus::Sold => return SOLD_COLOR,
        DealStatus::Gone => return GONE_COLOR,
        DealStatus::Active => {}
    }

    match deal_tier(message.deal_percent) {
        DealTier::Legendary => LEGENDARY_COLOR,
        DealTier::Epic => EPIC_COLOR,
        DealTier::Rare => RARE_COLOR,
        DealTier::Uncommon => UNCOMMON_COLOR,
        DealTier::Poor => POOR_COLOR,
    }
}

pub fn build_message(message: &DealMessage) -> Value {
    let item = message.item;
    let item_id = item.id;
    let rolimons_folder = if item.is_bundle { "bundle" } else { "item" };
    let listed_at = message.listed_at;
    let title = match message.status {
        DealStatus::Active => "Deal notifier",
        DealStatus::Gone => "Deal gone",
        DealStatus::Sold => "Deal sold",
    };
    let time_text = match message.ended_at {
        Some(ended_at) => format!("-# Listed <t:{listed_at}:f>, ended <t:{ended_at}:R>"),
        None => format!("-# Listed <t:{listed_at}:R> at <t:{listed_at}:t>"),
    };

    build_alert(
        message_color(message),
        &format!("### {title}\n{time_text}"),
        &[
            (
                "Rolimons",
                format!("https://www.rolimons.com/{rolimons_folder}/{item_id}"),
            ),
            ("Roblox", build_item_url(item_id, item.is_bundle)),
        ],
    )
}
