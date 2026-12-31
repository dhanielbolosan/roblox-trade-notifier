//! Finds items by name or by Rolimon's short name, like PV.

use serde_json::Value;
use crate::rolimons::ItemValues;

const NAME_INDEX: usize = 0;
const SHORT_NAME_INDEX: usize = 1;

fn read_text(item_values: &[Value], index: usize) -> &str {
    item_values
        .get(index)
        .and_then(Value::as_str)
        .unwrap_or_default()
}

pub fn read_name(values: &ItemValues, item_id: u64) -> Option<&str> {
    let item_values = values.get(&item_id.to_string())?;

    Some(read_text(item_values, NAME_INDEX))
}

pub fn read_short_name(values: &ItemValues, item_id: u64) -> Option<&str> {
    let item_values = values.get(&item_id.to_string())?;
    let short_name = read_text(item_values, SHORT_NAME_INDEX);

    if short_name.is_empty() {
        read_name(values, item_id)
    } else {
        Some(short_name)
    }
}

fn find_items(values: &ItemValues, is_match: impl Fn(&str, &str) -> bool) -> Vec<(u64, String)> {
    values
        .iter()
        .filter_map(|(item_id, item_values)| {
            let name = read_text(item_values, NAME_INDEX);
            let short_name = read_text(item_values, SHORT_NAME_INDEX);
            if !is_match(&name.to_lowercase(), &short_name.to_lowercase()) {
                return None;
            }

            Some((item_id.parse().ok()?, name.to_string()))
        })
        .collect()
}

pub fn find_matches(values: &ItemValues, search: &str) -> Vec<(u64, String)> {
    let search = search.trim().to_lowercase();
    if search.is_empty() {
        return Vec::new();
    }

    let mut matches = find_items(values, |name, short_name| {
        name == search || short_name == search
    });
    if matches.is_empty() {
        matches = find_items(values, |name, _| name.contains(&search));
    }
    matches.sort_by_cached_key(|(_, name)| {
        let name = name.to_lowercase();
        (!name.starts_with(&search), name)
    });

    matches
}

#[cfg(test)]
#[path = "tests/items_search.rs"]
mod tests;
