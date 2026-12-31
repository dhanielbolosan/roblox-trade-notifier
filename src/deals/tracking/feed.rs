//! Reads items and prices from Rolimon's.
//!
//! The deals page gives us every item, at the start and every so often after.
//! In between, a small live feed tells us which prices and RAPs just changed.

use std::collections::HashMap;
use std::error::Error;
use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::{Deserializer, Value};
use super::rules::{Item, Trend};
use crate::web;

const DEALS_PAGE_URL: &str = "https://www.rolimons.com/deals";
const DEAL_ACTIVITY_URL: &str = "https://api.rolimons.com/market/v2/dealactivity";
const ITEM_VALUES_URL: &str = "https://api.rolimons.com/items/v2/itemdetails";

const PRICE_CHANGE: u8 = 0;
const RAP_CHANGE: u8 = 1;
const BUNDLE: u8 = 2;

const DETAILS_PROJECTED_INDEX: usize = 4;
const DETAILS_VALUE_INDEX: usize = 5;
const VALUES_TREND_INDEX: usize = 6;

#[derive(Deserialize)]
struct ItemValuesResponse {
    items: HashMap<String, Vec<Value>>,
}

#[derive(Deserialize)]
struct ActivityResponse {
    activities: Vec<Activity>,
}

#[derive(Deserialize)]
pub struct Activity {
    changed_at: i64,
    kind: u8,
    item_id: u64,
    item_type: u8,
    amount: i64,
}

#[derive(Deserialize)]
struct Listing {
    name: String,
    changed_at: i64,
    price: i64,
    rap: i64,
    item_type: u8,
    item_id: u64,
}

fn read_page_variable<Variable: DeserializeOwned>(
    page: &str,
    name: &str,
) -> Result<Variable, Box<dyn Error>> {
    let (_, variable_text) = page
        .split_once(&format!("var {name} = "))
        .ok_or("The Rolimon's deals page has changed")?;
    let variable = Deserializer::from_str(variable_text)
        .into_iter()
        .next()
        .ok_or("The Rolimon's deals page has no items")??;

    Ok(variable)
}

fn read_items(
    page: &str,
    values: &HashMap<String, Vec<Value>>,
) -> Result<HashMap<String, Item>, Box<dyn Error>> {
    let details: HashMap<String, Vec<Value>> = read_page_variable(page, "item_details")?;
    let listings: HashMap<String, Listing> = read_page_variable(page, "item_activity")?;

    let items = listings
        .into_iter()
        .filter_map(|(item_key, listing)| {
            let item_details = details.get(&item_key)?;
            let trend = values
                .get(&listing.item_id.to_string())
                .and_then(|fields| fields.get(VALUES_TREND_INDEX)?.as_i64());

            let item = Item {
                id: listing.item_id,
                is_bundle: listing.item_type == BUNDLE,
                name: listing.name,
                price: listing.price,
                rap: listing.rap,
                value: item_details.get(DETAILS_VALUE_INDEX)?.as_i64(),
                trend: match trend {
                    Some(0) => Trend::Lowering,
                    Some(1) => Trend::Unstable,
                    _ => Trend::Other,
                },
                is_projected: item_details.get(DETAILS_PROJECTED_INDEX)?.as_i64() == Some(1),
                price_changed_at: listing.changed_at,
                rap_changed_at: listing.changed_at,
            };

            Some((item_key, item))
        })
        .collect();

    Ok(items)
}

pub async fn fetch_items() -> Result<HashMap<String, Item>, Box<dyn Error>> {
    let page = web::fetch(DEALS_PAGE_URL, &[]).await?.text().await?;
    let values: ItemValuesResponse = web::fetch_json(ITEM_VALUES_URL, &[]).await?;

    read_items(&page, &values.items)
}

pub async fn fetch_activity() -> Result<Vec<Activity>, Box<dyn Error>> {
    let mut response: ActivityResponse = web::fetch_json(DEAL_ACTIVITY_URL, &[]).await?;
    response
        .activities
        .sort_by_key(|activity| activity.changed_at);

    Ok(response.activities)
}

pub fn apply_activity(items: &mut HashMap<String, Item>, activities: &[Activity]) {
    for activity in activities {
        let item_key = format!("{}:{}", activity.item_type, activity.item_id);
        let Some(item) = items.get_mut(&item_key) else {
            continue;
        };

        if activity.kind == PRICE_CHANGE && activity.changed_at > item.price_changed_at {
            item.price = activity.amount;
            item.price_changed_at = activity.changed_at;
        } else if activity.kind == RAP_CHANGE && activity.changed_at > item.rap_changed_at {
            item.rap = activity.amount;
            item.rap_changed_at = activity.changed_at;
        }
    }
}

#[cfg(test)]
#[path = "../tests/feed.rs"]
mod tests;
