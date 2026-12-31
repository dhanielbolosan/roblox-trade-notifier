//! The `/items` commands, and the item names Discord suggests as you type.

use std::collections::BTreeMap;
use std::error::Error;
use serde_json::{Value, json};
use worker::SqlStorage;
use super::FEATURE;
use super::items_search::{build_suggestions, find_item, list_all, list_tracked, list_watched};
use super::items_settings::Settings;
use super::items_snapshot::{ItemCopy, Snapshot};
use crate::commands::{Reply, build_search, build_subcommand, describe_switch, read_subcommand};
use crate::database::{load_settings, save_settings};
use crate::picture::shorten_with_decimals;
use crate::rolimons::ItemValues;

const REPLY_COLOR: u32 = 0xeb459e;
const MAX_TRACKED_ITEMS: usize = 25;

fn count_items(copies: &[ItemCopy]) -> BTreeMap<(&str, u64), Vec<&ItemCopy>> {
    let mut items: BTreeMap<(&str, u64), Vec<&ItemCopy>> = BTreeMap::new();
    for copy in copies {
        items
            .entry((&copy.name, copy.item_id))
            .or_default()
            .push(copy);
    }

    items
}

fn describe_item(
    snapshot: &Snapshot,
    settings: &Settings,
    (name, item_id): (&str, u64),
    count: usize,
    listed_rap: i64,
) -> String {
    let details = snapshot.details.get(&item_id);
    let count = match count {
        1 => String::new(),
        count => format!(" ×{count}"),
    };
    let rap = details.map_or(listed_rap, |details| details.rap);
    let value = match details.and_then(|details| details.value) {
        Some(value) => format!("{}, ", shorten_with_decimals(value)),
        None => String::new(),
    };
    let mute = if settings.is_muted(item_id) {
        " 🔕"
    } else {
        ""
    };

    format!(
        "**{name}**{count}{mute}\n{value}RAP {}",
        shorten_with_decimals(rap)
    )
}

fn describe_everything(snapshot: &Snapshot, settings: &Settings) -> String {
    let mut lines = vec![format!(
        "**Alerts:** {}\n",
        describe_switch(settings.is_enabled)
    )];
    lines.extend(
        count_items(&snapshot.copies)
            .into_iter()
            .map(|(item, copies)| {
                describe_item(snapshot, settings, item, copies.len(), copies[0].rap)
            }),
    );
    if !settings.tracked_items.is_empty() {
        lines.push("\n__Tracking__".to_string());
        lines.extend(
            settings
                .tracked_items
                .iter()
                .map(|(item_id, name)| describe_item(snapshot, settings, (name, *item_id), 1, 0)),
        );
    }

    lines.join("\n")
}

fn change_settings(
    settings: &mut Settings,
    snapshot: &mut Snapshot,
    values: &ItemValues,
    name: &str,
    value: Option<&Value>,
) -> Result<String, Box<dyn Error>> {
    match (name, value) {
        ("show", _) => Ok("Your items".to_string()),
        ("on" | "off", None) => {
            settings.is_enabled = name == "on";
            Ok(format!("Item alerts are {name}"))
        }
        ("on" | "off", Some(search)) => {
            let items = list_watched(snapshot, settings, values);
            let item = find_item(&items, search.as_str().unwrap_or_default())?;
            settings.switch_item(item.id, name == "on");
            Ok(format!("{}: {name}", item.name))
        }
        ("track", Some(search)) => {
            if settings.tracked_items.len() == MAX_TRACKED_ITEMS {
                return Err(format!("You can track up to {MAX_TRACKED_ITEMS} items").into());
            }
            let items = list_all(values);
            let item = find_item(&items, search.as_str().unwrap_or_default())?;
            settings.tracked_items.insert(item.id, item.name.clone());
            snapshot.start_watching(item.id, values);
            Ok(format!("Tracking {}", item.name))
        }
        ("untrack", Some(search)) => {
            let items = list_tracked(settings, values);
            let item = find_item(&items, search.as_str().unwrap_or_default())?;
            settings.tracked_items.remove(&item.id);
            settings.switch_item(item.id, true);
            Ok(format!("Stopped tracking {}", item.name))
        }
        _ => Err("Unknown command".into()),
    }
}

pub fn build_command() -> Value {
    let item = build_search("item", "One item, or leave empty for all alerts", false);
    let new_item = build_search("item", "A name, or a short name like PV", true);
    let tracked_item = build_search("item", "An item you track", true);

    json!({
        "name": FEATURE,
        "description": "Alerts about items you own or track",
        "options": [
            build_subcommand("on", "Turn item alerts on", std::slice::from_ref(&item)),
            build_subcommand("off", "Turn item alerts off", std::slice::from_ref(&item)),
            build_subcommand("show", "See your items and settings", &[]),
            build_subcommand("track", "Follow an item you don't own", &[new_item]),
            build_subcommand("untrack", "Stop following an item", &[tracked_item]),
        ],
    })
}

pub fn run_command(
    command: &Value,
    database: &SqlStorage,
    values: &ItemValues,
) -> Result<Reply, Box<dyn Error>> {
    let mut settings: Settings = load_settings(database, FEATURE)?;
    let mut snapshot = Snapshot::load(database)?;
    let (name, options) = read_subcommand(command).ok_or("Unknown command")?;

    let value = options.first().map(|(_, value)| *value);
    let title = change_settings(&mut settings, &mut snapshot, values, name, value)?;
    save_settings(database, FEATURE, &settings)?;
    snapshot.save(database)?;

    Ok(Reply {
        title,
        text: describe_everything(&snapshot, &settings),
        color: REPLY_COLOR,
    })
}

pub fn suggest_items(
    command: &Value,
    database: &SqlStorage,
    values: &ItemValues,
) -> Result<Vec<Value>, Box<dyn Error>> {
    let settings: Settings = load_settings(database, FEATURE)?;
    let (name, options) = read_subcommand(command).ok_or("Unknown command")?;
    let search = options
        .first()
        .and_then(|(_, value)| value.as_str())
        .unwrap_or_default();

    let items = match name {
        "track" => list_all(values),
        "untrack" => list_tracked(&settings, values),
        _ => list_watched(&Snapshot::load(database)?, &settings, values),
    };

    Ok(build_suggestions(items, search))
}

#[cfg(test)]
#[path = "tests/items_commands.rs"]
mod tests;
