//! Builds the Discord message of an item alert.

use serde_json::{Value, json};
use super::items_snapshot::ItemAlert;
use crate::discord::{PICTURE_URL, build_buttons};
use crate::roblox::build_item_url;

const ITEM_COLOR: u32 = 0x0084dd;

pub fn build_rolimons_url(item_id: u64) -> String {
    format!("https://www.rolimons.com/item/{item_id}")
}

pub fn build_message(alert: &ItemAlert) -> Value {
    let links = [
        ("Rolimons", build_rolimons_url(alert.item_id)),
        ("Roblox", build_item_url(alert.item_id, false)),
    ];

    json!({
        "embeds": [{
            "color": ITEM_COLOR,
            "title": alert.name,
            "description": alert.text,
            "thumbnail": { "url": PICTURE_URL },
        }],
        "components": [build_buttons(&links)],
    })
}
