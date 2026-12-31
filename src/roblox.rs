//! Reads from Roblox: your Robux balance, and item and player pictures.
//!
//! Only `fetch_signed_in` uses your cookie, and it only reads.
//! Nothing here can buy or trade.

use std::collections::HashMap;
use std::error::Error;
use serde::Deserialize;
use serde::de::DeserializeOwned;
use crate::web;

const SIGNED_IN_USER_URL: &str = "https://users.roblox.com/v1/users/authenticated";
const ITEM_THUMBNAILS_URL: &str = "https://thumbnails.roblox.com/v1/assets";
const BUNDLE_THUMBNAILS_URL: &str = "https://thumbnails.roblox.com/v1/bundles/thumbnails";
const HEADSHOTS_URL: &str = "https://thumbnails.roblox.com/v1/users/avatar-headshot";
const LARGE_SIZE: &str = "420x420";
const SMALL_SIZE: &str = "150x150";

#[derive(Deserialize)]
struct SignedInUser {
    id: u64,
}

#[derive(Deserialize)]
struct Balance {
    robux: i64,
}

#[derive(Deserialize)]
struct ThumbnailsResponse {
    data: Vec<Thumbnail>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Thumbnail {
    target_id: u64,
    image_url: Option<String>,
}

pub async fn fetch_signed_in<Answer: DeserializeOwned>(
    url: &str,
    cookie: &str,
) -> Result<Answer, Box<dyn Error>> {
    let cookie_header = format!(".ROBLOSECURITY={cookie}");

    web::fetch_json(url, &[("Cookie", cookie_header.as_str())]).await
}

pub async fn fetch_robux_balance(cookie: &str) -> Result<i64, Box<dyn Error>> {
    let user: SignedInUser = fetch_signed_in(SIGNED_IN_USER_URL, cookie).await?;
    let balance_url = format!("https://economy.roblox.com/v1/users/{}/currency", user.id);
    let balance: Balance = fetch_signed_in(&balance_url, cookie).await?;

    Ok(balance.robux)
}

pub fn build_item_url(item_id: u64, is_bundle: bool) -> String {
    let folder = if is_bundle { "bundles" } else { "catalog" };

    format!("https://www.roblox.com/{folder}/{item_id}")
}

fn choose_thumbnails(is_bundle: bool) -> (&'static str, &'static str) {
    if is_bundle {
        (BUNDLE_THUMBNAILS_URL, "bundleIds")
    } else {
        (ITEM_THUMBNAILS_URL, "assetIds")
    }
}

async fn fetch_pictures(
    thumbnails_url: &str,
    id_name: &str,
    ids: &[u64],
    size: &str,
) -> Result<HashMap<u64, Vec<u8>>, Box<dyn Error>> {
    let mut pictures = HashMap::new();
    if ids.is_empty() {
        return Ok(pictures);
    }

    let id_list: Vec<String> = ids.iter().map(u64::to_string).collect();
    let search_url = format!(
        "{thumbnails_url}?{id_name}={}&size={size}&format=Png",
        id_list.join(",")
    );
    let response: ThumbnailsResponse = web::fetch_json(&search_url, &[]).await?;

    for thumbnail in response.data {
        let image_url = thumbnail.image_url.unwrap_or_default();
        // A picture that isn't ready is left blank, so the alert still goes out.
        if let Ok(mut image) = web::fetch(&image_url, &[]).await {
            pictures.insert(thumbnail.target_id, image.bytes().await?);
        }
    }

    Ok(pictures)
}

pub async fn fetch_thumbnail(item_id: u64, is_bundle: bool) -> Result<Vec<u8>, Box<dyn Error>> {
    let (thumbnails_url, id_name) = choose_thumbnails(is_bundle);
    let mut pictures = fetch_pictures(thumbnails_url, id_name, &[item_id], LARGE_SIZE).await?;

    Ok(pictures
        .remove(&item_id)
        .ok_or("Roblox sent no thumbnail")?)
}

pub async fn fetch_small_thumbnails(
    item_ids: &[u64],
    is_bundle: bool,
) -> Result<HashMap<u64, Vec<u8>>, Box<dyn Error>> {
    let (thumbnails_url, id_name) = choose_thumbnails(is_bundle);

    fetch_pictures(thumbnails_url, id_name, item_ids, SMALL_SIZE).await
}

pub async fn fetch_headshot(user_id: u64) -> Result<Vec<u8>, Box<dyn Error>> {
    let mut pictures = fetch_pictures(HEADSHOTS_URL, "userIds", &[user_id], SMALL_SIZE).await?;

    Ok(pictures.remove(&user_id).ok_or("Roblox sent no headshot")?)
}
