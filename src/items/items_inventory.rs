//! Finds every limited you own, using public pages only.
//!
//! Roblox's list is always up to date but leaves out items on hold.
//! Rolimon's list has those but can be hours old. So items missing from
//! Roblox's list are looked up one by one.
//!
//! Limited faces were turned into heads. Trading the head away leaves the old
//! face in your inventory, so a face only counts if Rolimon's lists it too.

use std::collections::{BTreeSet, HashMap};
use std::error::Error;
use serde::Deserialize;
use super::items_snapshot::{ItemCopy, Snapshot};
use crate::web;

const INVENTORY_URL: &str = "https://inventory.roblox.com/v1/users";
const ANY_TYPE: &str = "";
const FACE_TYPE: &str = "Face";
const PLAYER_ITEMS_URL: &str = "https://api.rolimons.com/players/v1/playerassets";

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct InventoryPage {
    next_page_cursor: Option<String>,
    data: Vec<Collectible>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Collectible {
    user_asset_id: u64,
    asset_id: u64,
    name: String,
    recent_average_price: Option<i64>,
}

#[derive(Deserialize)]
struct OwnedItems {
    data: Vec<OwnedItem>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct OwnedItem {
    id: u64,
    name: String,
    instance_id: u64,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct PlayerItems {
    player_assets: HashMap<u64, Vec<u64>>,
}

async fn fetch_listed_copies(
    user_id: &str,
    asset_type: &str,
) -> Result<Vec<ItemCopy>, Box<dyn Error>> {
    let mut copies = Vec::new();
    let mut cursor = String::new();

    loop {
        let url = format!(
            "{INVENTORY_URL}/{user_id}/assets/collectibles?assetType={asset_type}&limit=100&sortOrder=Desc&cursor={cursor}"
        );
        let page: InventoryPage = web::fetch_json(&url, &[]).await?;
        copies.extend(page.data.into_iter().map(|collectible| ItemCopy {
            id: collectible.user_asset_id,
            item_id: collectible.asset_id,
            name: collectible.name,
            rap: collectible.recent_average_price.unwrap_or_default(),
        }));

        match page.next_page_cursor {
            Some(next_cursor) => cursor = next_cursor,
            None => return Ok(copies),
        }
    }
}

async fn fetch_item_copies(user_id: &str, item_id: u64) -> Result<Vec<ItemCopy>, Box<dyn Error>> {
    let url = format!("{INVENTORY_URL}/{user_id}/items/Asset/{item_id}?limit=100");
    let owned_items: OwnedItems = web::fetch_json(&url, &[]).await?;

    Ok(owned_items
        .data
        .into_iter()
        .map(|item| ItemCopy {
            id: item.instance_id,
            item_id: item.id,
            name: item.name,
            rap: 0,
        })
        .collect())
}

fn find_unlisted_items(
    listed_copies: &[ItemCopy],
    snapshot: &Snapshot,
    player_items: &PlayerItems,
) -> BTreeSet<u64> {
    let is_listed = |copy_id: u64| listed_copies.iter().any(|copy| copy.id == copy_id);
    let known_copies = snapshot
        .known_copies()
        .map(|copy| (copy.item_id, copy.id))
        .chain(
            player_items
                .player_assets
                .iter()
                .flat_map(|(item_id, copy_ids)| {
                    copy_ids.iter().map(|copy_id| (*item_id, *copy_id))
                }),
        );

    known_copies
        .filter(|(_, copy_id)| !is_listed(*copy_id))
        .map(|(item_id, _)| item_id)
        .chain(snapshot.received_item_ids.iter().copied())
        .collect()
}

fn remove_leftover_faces(
    copies: &mut Vec<ItemCopy>,
    faces: &[ItemCopy],
    player_items: &PlayerItems,
) {
    copies.retain(|copy| {
        let is_face = faces.iter().any(|face| face.id == copy.id);
        let is_on_rolimons = player_items
            .player_assets
            .get(&copy.item_id)
            .is_some_and(|copy_ids| copy_ids.contains(&copy.id));

        !is_face || is_on_rolimons
    });
}

pub async fn fetch_copies(
    user_id: &str,
    snapshot: &Snapshot,
) -> Result<Vec<ItemCopy>, Box<dyn Error>> {
    let mut copies = fetch_listed_copies(user_id, ANY_TYPE).await?;
    let faces = fetch_listed_copies(user_id, FACE_TYPE).await?;
    let player_items: PlayerItems =
        web::fetch_json(&format!("{PLAYER_ITEMS_URL}/{user_id}"), &[]).await?;

    for item_id in find_unlisted_items(&copies, snapshot, &player_items) {
        for item_copy in fetch_item_copies(user_id, item_id).await? {
            if !copies.iter().any(|copy| copy.id == item_copy.id) {
                copies.push(item_copy);
            }
        }
    }
    remove_leftover_faces(&mut copies, &faces, &player_items);

    Ok(copies)
}

#[cfg(test)]
#[path = "tests/items_inventory.rs"]
mod tests;
