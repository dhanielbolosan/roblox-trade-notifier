//! Finds items by name, by Rolimon's short name like PV, or by ID.

use std::collections::BTreeMap;
use std::error::Error;
use serde_json::{Value, json};
use super::items_settings::Settings;
use super::items_snapshot::Snapshot;
use crate::rolimons::ItemValues;

const NAME_INDEX: usize = 0;
const SHORT_NAME_INDEX: usize = 1;
const MAX_SUGGESTIONS: usize = 25;

pub struct KnownItem {
    pub id: u64,
    pub name: String,
    short_name: String,
}

fn read_text(values: &ItemValues, item_id: &str, index: usize) -> String {
    values
        .get(item_id)
        .and_then(|item_values| item_values.get(index)?.as_str())
        .unwrap_or_default()
        .to_string()
}

fn build_item(id: u64, name: &str, values: &ItemValues) -> KnownItem {
    KnownItem {
        id,
        name: name.to_string(),
        short_name: read_text(values, &id.to_string(), SHORT_NAME_INDEX),
    }
}

pub fn list_all(values: &ItemValues) -> Vec<KnownItem> {
    values
        .keys()
        .filter_map(|item_id| {
            let name = read_text(values, item_id, NAME_INDEX);
            Some(build_item(item_id.parse().ok()?, &name, values))
        })
        .collect()
}

pub fn list_tracked(settings: &Settings, values: &ItemValues) -> Vec<KnownItem> {
    settings
        .tracked_items
        .iter()
        .map(|(item_id, name)| build_item(*item_id, name, values))
        .collect()
}

pub fn list_watched(
    snapshot: &Snapshot,
    settings: &Settings,
    values: &ItemValues,
) -> Vec<KnownItem> {
    let mut names: BTreeMap<u64, &String> = BTreeMap::new();
    names.extend(settings.tracked_items.iter().map(|(id, name)| (*id, name)));
    names.extend(
        snapshot
            .copies
            .iter()
            .map(|copy| (copy.item_id, &copy.name)),
    );

    names
        .into_iter()
        .map(|(item_id, name)| build_item(item_id, name, values))
        .collect()
}

pub fn find_item<'items>(
    items: &'items [KnownItem],
    search: &str,
) -> Result<&'items KnownItem, Box<dyn Error>> {
    let search = search.trim().to_lowercase();
    // A picked suggestion arrives as an ID. Typed text arrives as it is.
    let is_exact = |item: &&KnownItem| {
        item.id.to_string() == search
            || item.short_name.to_lowercase() == search
            || item.name.to_lowercase() == search
    };
    let is_similar = |item: &&KnownItem| item.name.to_lowercase().contains(&search);

    let mut matches: Vec<&KnownItem> = items.iter().filter(is_exact).collect();
    if matches.is_empty() {
        matches = items.iter().filter(is_similar).collect();
    }

    match matches.as_slice() {
        [item] => Ok(item),
        [] => Err(format!("No item matches \"{search}\"").into()),
        _ => Err("More than one item matches, so pick one from the list".into()),
    }
}

pub fn build_suggestions(mut items: Vec<KnownItem>, search: &str) -> Vec<Value> {
    let search = search.trim().to_lowercase();
    items.retain(|item| {
        item.name.to_lowercase().contains(&search)
            || item.short_name.to_lowercase().starts_with(&search)
    });
    items.sort_by_cached_key(|item| {
        let name = item.name.to_lowercase();
        (
            item.short_name.to_lowercase() != search,
            !name.starts_with(&search),
            name,
        )
    });

    items
        .iter()
        .take(MAX_SUGGESTIONS)
        .map(|item| {
            let label = if item.short_name.is_empty() {
                item.name.clone()
            } else {
                format!("{} ({})", item.name, item.short_name)
            };
            json!({ "name": label, "value": item.id.to_string() })
        })
        .collect()
}

#[cfg(test)]
#[path = "tests/items_search.rs"]
mod tests;
