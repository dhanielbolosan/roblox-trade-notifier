//! Reads from Roblox: your Robux balance and item pictures.
//!
//! Only the balance uses your cookie. Nothing here can buy or trade.

use std::error::Error;
use serde::Deserialize;
use crate::web;

const SIGNED_IN_USER_URL: &str = "https://users.roblox.com/v1/users/authenticated";
const ITEM_THUMBNAILS_URL: &str = "https://thumbnails.roblox.com/v1/assets";
const BUNDLE_THUMBNAILS_URL: &str = "https://thumbnails.roblox.com/v1/bundles/thumbnails";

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
    image_url: String,
}

pub async fn fetch_robux_balance(cookie: &str) -> Result<i64, Box<dyn Error>> {
    let cookie_header = format!(".ROBLOSECURITY={cookie}");
    let headers = [("Cookie", cookie_header.as_str())];

    let user: SignedInUser = web::fetch_json(SIGNED_IN_USER_URL, &headers).await?;
    let balance_url = format!("https://economy.roblox.com/v1/users/{}/currency", user.id);
    let balance: Balance = web::fetch_json(&balance_url, &headers).await?;

    Ok(balance.robux)
}

pub fn build_item_url(item_id: u64, is_bundle: bool) -> String {
    let folder = if is_bundle { "bundles" } else { "catalog" };

    format!("https://www.roblox.com/{folder}/{item_id}")
}

pub async fn fetch_thumbnail(item_id: u64, is_bundle: bool) -> Result<Vec<u8>, Box<dyn Error>> {
    let (thumbnails_url, id_name) = if is_bundle {
        (BUNDLE_THUMBNAILS_URL, "bundleIds")
    } else {
        (ITEM_THUMBNAILS_URL, "assetIds")
    };

    let search_url = format!("{thumbnails_url}?{id_name}={item_id}&size=420x420&format=Png");
    let response: ThumbnailsResponse = web::fetch_json(&search_url, &[]).await?;
    let thumbnail = response
        .data
        .into_iter()
        .next()
        .ok_or("Roblox sent no thumbnail")?;

    Ok(web::fetch(&thumbnail.image_url, &[]).await?.bytes().await?)
}
