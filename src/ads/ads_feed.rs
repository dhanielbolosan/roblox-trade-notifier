//! Reads the newest trade ads from Rolimon's. The list covers about 3 minutes.

use std::error::Error;
use serde::Deserialize;
use crate::web;

const RECENT_ADS_URL: &str = "https://api.rolimons.com/tradeads/v1/getrecentads";

#[derive(Default, Deserialize)]
#[serde(default)]
pub struct AdSide {
    pub items: Vec<u64>,
    pub robux: i64,
    pub tags: Vec<u64>,
}

// Rolimon's sends each ad as a list, so the order of these fields matters.
#[derive(Deserialize)]
pub struct TradeAd {
    _id: u64,
    pub posted_at: i64,
    pub player_id: u64,
    pub username: String,
    pub offer: AdSide,
    pub request: AdSide,
}

#[derive(Deserialize)]
struct RecentAds {
    trade_ads: Vec<TradeAd>,
}

pub async fn fetch_recent_ads() -> Result<Vec<TradeAd>, Box<dyn Error>> {
    let recent_ads: RecentAds = web::fetch_json(RECENT_ADS_URL, &[]).await?;

    Ok(recent_ads.trade_ads)
}

#[cfg(test)]
#[path = "tests/ads_feed.rs"]
mod tests;
