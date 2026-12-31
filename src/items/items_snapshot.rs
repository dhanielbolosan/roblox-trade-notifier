//! Remembers what you own and what it was worth, and notices what changed.
//!
//! Every check compares the new list with the remembered one. An alert waits
//! in the snapshot until your phone gets it, so a failure can't lose it.

use std::collections::{BTreeMap, HashMap};
use std::error::Error;
use std::time::Duration;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use worker::SqlStorage;
use super::FEATURE;
use super::items_settings::Settings;
use crate::database::{load_settings, save_settings};
use crate::picture::{format_robux, shorten_with_decimals};
use crate::rolimons::{ItemValues, Trend, read_trend};

const SNAPSHOT: &str = "items_snapshot";
const RAP_INDEX: usize = 2;
const VALUE_INDEX: usize = 3;
const PROJECTED_INDEX: usize = 7;
const RARE_INDEX: usize = 9;
// This gives the extension time to say if the item was sold or traded.
const EXPLANATION_WAIT: Duration = Duration::from_secs(180);

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct ItemCopy {
    pub id: u64,
    pub item_id: u64,
    pub name: String,
    pub rap: i64,
    // Copies saved before this existed count as tradable.
    #[serde(default)]
    pub is_on_hold: bool,
}

pub struct OwnedItem {
    pub id: u64,
    pub name: String,
    pub tradable_count: usize,
    pub is_muted: bool,
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct ItemDetails {
    pub rap: i64,
    pub value: Option<i64>,
    pub is_projected: bool,
    pub is_rare: bool,
    pub trend: Trend,
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct ItemAlert {
    pub item_id: u64,
    pub name: String,
    pub text: String,
}

#[derive(Serialize, Deserialize)]
struct MissingCopy {
    copy: ItemCopy,
    missing_since: i64,
}

#[derive(Default, Serialize, Deserialize)]
pub struct Snapshot {
    pub copies: Vec<ItemCopy>,
    pub details: HashMap<u64, ItemDetails>,
    pub received_item_ids: Vec<u64>,
    pub waiting_alerts: Vec<ItemAlert>,
    missing: Vec<MissingCopy>,
    explained_names: Vec<String>,
}

fn read_details(item_values: &[Value]) -> Option<ItemDetails> {
    let read_number = |index: usize| item_values.get(index).and_then(Value::as_i64);

    Some(ItemDetails {
        rap: read_number(RAP_INDEX)?,
        value: read_number(VALUE_INDEX).filter(|value| *value > 0),
        is_projected: read_number(PROJECTED_INDEX) == Some(1),
        is_rare: read_number(RARE_INDEX) == Some(1),
        trend: read_trend(item_values),
    })
}

fn find_percent(old_amount: i64, new_amount: i64) -> f64 {
    (new_amount - old_amount) as f64 / old_amount as f64 * 100.0
}

fn describe_amounts(label: &str, old_amount: i64, new_amount: i64) -> String {
    format!(
        "{label} {} → {} ({:+.1}%)",
        format_robux(old_amount),
        format_robux(new_amount),
        find_percent(old_amount, new_amount)
    )
}

fn describe_trend(trend: Trend) -> Option<&'static str> {
    match trend {
        Trend::Lowering => Some("Lowering"),
        Trend::Unstable => Some("Unstable"),
        Trend::Other => None,
    }
}

fn describe_changes(old: &ItemDetails, new: &ItemDetails) -> Vec<String> {
    let mut changes = Vec::new();

    if old.value != new.value {
        changes.push(match (old.value, new.value) {
            (Some(old_value), Some(new_value)) => describe_amounts("Value", old_value, new_value),
            (_, Some(new_value)) => format!("Value {}", shorten_with_decimals(new_value)),
            (_, None) => "No value".to_string(),
        });
    }
    if old.is_projected != new.is_projected {
        changes.push(if new.is_projected {
            "⚠️ Projected".to_string()
        } else {
            "Not projected".to_string()
        });
    }
    if old.is_rare != new.is_rare {
        changes.push(if new.is_rare {
            "💎 Rare".to_string()
        } else {
            "Not rare".to_string()
        });
    }
    if old.trend != new.trend {
        match (describe_trend(old.trend), describe_trend(new.trend)) {
            (_, Some(new_trend)) => changes.push(new_trend.to_string()),
            (Some(old_trend), None) => changes.push(format!("Not {}", old_trend.to_lowercase())),
            (None, None) => {}
        }
    }
    if old.rap != new.rap {
        changes.push(describe_amounts("RAP", old.rap, new.rap));
    }

    changes
}

pub fn list_owned_items(database: &SqlStorage) -> Result<Vec<OwnedItem>, Box<dyn Error>> {
    let settings: Settings = load_settings(database, FEATURE)?;

    Ok(Snapshot::load(database)?.list_owned_items(&settings))
}

impl Snapshot {
    fn list_owned_items(&self, settings: &Settings) -> Vec<OwnedItem> {
        let names: BTreeMap<&str, u64> = self
            .known_copies()
            .map(|copy| (copy.name.as_str(), copy.item_id))
            .collect();

        names
            .into_iter()
            .map(|(name, item_id)| OwnedItem {
                id: item_id,
                name: name.to_string(),
                tradable_count: self
                    .copies
                    .iter()
                    .filter(|copy| copy.item_id == item_id && !copy.is_on_hold)
                    .count(),
                is_muted: settings.is_muted(item_id),
            })
            .collect()
    }

    pub fn load(database: &SqlStorage) -> Result<Snapshot, Box<dyn Error>> {
        load_settings(database, SNAPSHOT)
    }

    pub fn save(&self, database: &SqlStorage) -> Result<(), Box<dyn Error>> {
        save_settings(database, SNAPSHOT, self)
    }

    pub fn start_watching(&mut self, item_id: u64, values: &ItemValues) {
        let details = values
            .get(&item_id.to_string())
            .and_then(|item_values| read_details(item_values));
        if let Some(details) = details {
            self.details.entry(item_id).or_insert(details);
        }
    }

    pub fn known_copies(&self) -> impl Iterator<Item = &ItemCopy> {
        let missing_copies = self.missing.iter().map(|missing| &missing.copy);

        self.copies.iter().chain(missing_copies)
    }

    fn add_alert(&mut self, item_id: u64, name: &str, text: String) {
        self.waiting_alerts.push(ItemAlert {
            item_id,
            name: name.to_string(),
            text,
        });
    }

    fn update_copies(&mut self, copies: Vec<ItemCopy>, now: i64) -> Vec<ItemCopy> {
        let is_owned = |old_copy: &ItemCopy| copies.iter().any(|copy| copy.id == old_copy.id);
        self.missing.retain(|missing| !is_owned(&missing.copy));

        let gone: Vec<ItemCopy> = self
            .copies
            .iter()
            .filter(|copy| !is_owned(copy))
            .cloned()
            .collect();
        let (explained, unexplained): (Vec<ItemCopy>, Vec<ItemCopy>) = gone
            .into_iter()
            .partition(|copy| self.explained_names.contains(&copy.name));
        self.explained_names
            .retain(|name| !explained.iter().any(|copy| copy.name == *name));
        self.missing
            .extend(unexplained.into_iter().map(|copy| MissingCopy {
                copy,
                missing_since: now,
            }));
        self.copies = copies;

        let (left, missing) = std::mem::take(&mut self.missing)
            .into_iter()
            .partition(|missing| now - missing.missing_since >= EXPLANATION_WAIT.as_secs() as i64);
        self.missing = missing;

        left.into_iter().map(|missing| missing.copy).collect()
    }

    fn update_details(&mut self, values: &ItemValues, settings: &Settings) {
        let mut watched_items: HashMap<u64, String> = HashMap::new();
        watched_items.extend(settings.tracked_items.clone());
        watched_items.extend(
            self.copies
                .iter()
                .map(|copy| (copy.item_id, copy.name.clone())),
        );
        self.details
            .retain(|item_id, _| watched_items.contains_key(item_id));

        for (item_id, name) in watched_items {
            let Some(details) = values
                .get(&item_id.to_string())
                .and_then(|item_values| read_details(item_values))
            else {
                continue;
            };

            let changes = match self.details.get(&item_id) {
                Some(old_details) => describe_changes(old_details, &details),
                None => Vec::new(),
            };
            self.details.insert(item_id, details);

            if !changes.is_empty() && settings.allows(item_id) {
                self.add_alert(item_id, &name, changes.join("\n"));
            }
        }
    }

    pub fn update(
        &mut self,
        copies: Vec<ItemCopy>,
        values: &ItemValues,
        settings: &Settings,
        now: i64,
    ) {
        for copy in self.update_copies(copies, now) {
            if settings.allows(copy.item_id) {
                self.add_alert(copy.item_id, &copy.name, "Sold or traded".to_string());
            }
        }

        self.update_details(values, settings);
    }

    pub fn explain_departure(&mut self, name: &str) -> Option<u64> {
        if let Some(position) = self
            .missing
            .iter()
            .position(|missing| missing.copy.name == name)
        {
            return Some(self.missing.remove(position).copy.item_id);
        }

        let item_id = self.copies.iter().find(|copy| copy.name == name)?.item_id;
        if !self
            .explained_names
            .iter()
            .any(|explained_name| explained_name == name)
        {
            self.explained_names.push(name.to_string());
        }

        Some(item_id)
    }

    pub fn record_sale(&mut self, name: &str, robux_after_tax: i64, settings: &Settings) {
        // An unknown item already had its alert, or was never on your list.
        let Some(item_id) = self.explain_departure(name) else {
            return;
        };

        if settings.allows(item_id) {
            let text = format!("Sold for {} a/t", format_robux(robux_after_tax));
            self.add_alert(item_id, name, text);
        }
    }
}

#[cfg(test)]
#[path = "tests/items_snapshot.rs"]
mod tests;
