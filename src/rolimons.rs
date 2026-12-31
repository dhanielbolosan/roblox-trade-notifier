//! Reads every item's value and warnings from Rolimon's.

use std::collections::HashMap;
use std::error::Error;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use crate::web;

const ITEM_VALUES_URL: &str = "https://api.rolimons.com/items/v2/itemdetails";
const TREND_INDEX: usize = 6;

pub type ItemValues = HashMap<String, Vec<Value>>;

#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub enum Trend {
    Lowering,
    Unstable,
    Other,
}

#[derive(Deserialize)]
struct ItemValuesResponse {
    items: ItemValues,
}

pub fn read_trend(item_values: &[Value]) -> Trend {
    match item_values.get(TREND_INDEX).and_then(Value::as_i64) {
        Some(0) => Trend::Lowering,
        Some(1) => Trend::Unstable,
        _ => Trend::Other,
    }
}

pub async fn fetch_item_values() -> Result<ItemValues, Box<dyn Error>> {
    let response: ItemValuesResponse = web::fetch_json(ITEM_VALUES_URL, &[]).await?;

    Ok(response.items)
}
