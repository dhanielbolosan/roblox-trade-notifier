//! The items page of the menu: your items, and what you mute and track.

use std::collections::BTreeMap;
use std::error::Error;
use serde_json::Value;
use worker::SqlStorage;
use super::FEATURE;
use super::items_search::{find_matches, read_name};
use super::items_settings::Settings;
use super::items_snapshot::Snapshot;
use crate::database::{load_settings, save_settings};
use crate::menu::{
    Action, BLUE, GRAY, MAX_OPTIONS, SWITCH, SelectOption, build_button, build_divider, build_form,
    build_row, build_section, build_select, build_switch, build_text,
};
use crate::picture::format_robux;
use crate::rolimons::ItemValues;

const MAX_TRACKED_ITEMS: usize = 25;
const MAX_MATCHES: usize = 10;
const MAX_BUTTONS_PER_ROW: usize = 5;

struct OwnedItem<'snapshot> {
    name: &'snapshot str,
    count: usize,
    listed_rap: i64,
}

fn list_owned(snapshot: &Snapshot) -> BTreeMap<u64, OwnedItem<'_>> {
    let mut items = BTreeMap::new();
    for copy in &snapshot.copies {
        let item = items.entry(copy.item_id).or_insert(OwnedItem {
            name: &copy.name,
            count: 0,
            listed_rap: copy.rap,
        });
        item.count += 1;
    }

    items
}

fn list_tracked_only<'settings>(
    snapshot: &Snapshot,
    settings: &'settings Settings,
) -> Vec<(u64, &'settings str)> {
    let owned_items = list_owned(snapshot);

    settings
        .tracked_items
        .iter()
        .filter(|(item_id, _)| !owned_items.contains_key(item_id))
        .map(|(item_id, name)| (*item_id, name.as_str()))
        .collect()
}

fn describe_item(
    snapshot: &Snapshot,
    settings: &Settings,
    item_id: u64,
    item: &OwnedItem,
) -> String {
    let details = snapshot.details.get(&item_id);
    let count = match item.count {
        1 => String::new(),
        count => format!(" ×{count}"),
    };
    let mute = if settings.is_muted(item_id) {
        " 🔕"
    } else {
        ""
    };
    let value = match details.and_then(|details| details.value) {
        Some(value) => format!("**{}** ", format_robux(value)),
        None => String::new(),
    };
    let rap = details.map_or(item.listed_rap, |details| details.rap);

    format!(
        "{}{count}{mute} {value}(RAP {})",
        item.name,
        format_robux(rap)
    )
}

fn describe_owned(snapshot: &Snapshot, settings: &Settings) -> String {
    let lines: Vec<String> = list_owned(snapshot)
        .iter()
        .map(|(item_id, item)| describe_item(snapshot, settings, *item_id, item))
        .collect();

    lines.join("\n")
}

fn describe_tracked(snapshot: &Snapshot, settings: &Settings) -> String {
    let lines: Vec<String> = list_tracked_only(snapshot, settings)
        .into_iter()
        .map(|(item_id, name)| {
            let item = OwnedItem {
                name,
                count: 1,
                listed_rap: 0,
            };
            describe_item(snapshot, settings, item_id, &item)
        })
        .collect();

    lines.join("\n")
}

fn build_item_select<'names>(
    id: &str,
    placeholder: &str,
    items: impl Iterator<Item = (u64, &'names str)>,
    is_chosen: impl Fn(u64) -> bool,
) -> Value {
    let options: Vec<SelectOption> = items
        .take(MAX_OPTIONS)
        .map(|(item_id, name)| SelectOption {
            label: name.to_string(),
            value: item_id.to_string(),
            is_chosen: is_chosen(item_id),
        })
        .collect();

    build_select(id, placeholder, &options)
}

fn list_mutable(snapshot: &Snapshot, settings: &Settings) -> Vec<(u64, String)> {
    let owned_items = list_owned(snapshot);
    let owned_names = owned_items
        .iter()
        .map(|(item_id, item)| (*item_id, item.name));

    owned_names
        .chain(list_tracked_only(snapshot, settings))
        .map(|(item_id, name)| (item_id, name.to_string()))
        .take(MAX_OPTIONS)
        .collect()
}

pub fn summarize(database: &SqlStorage) -> Result<String, Box<dyn Error>> {
    let settings: Settings = load_settings(database, FEATURE)?;
    let snapshot = Snapshot::load(database)?;

    Ok(format!(
        "{} owned, {} tracked, {} muted",
        snapshot.copies.len(),
        settings.tracked_items.len(),
        settings.muted_ids.len()
    ))
}

pub fn build_page(database: &SqlStorage) -> Result<Vec<Value>, Box<dyn Error>> {
    let settings: Settings = load_settings(database, FEATURE)?;

    Ok(fill_page(&Snapshot::load(database)?, &settings))
}

fn fill_page(snapshot: &Snapshot, settings: &Settings) -> Vec<Value> {
    let switch = build_switch(settings.is_enabled, "items:items:switch");
    let mut page = vec![build_section("## Items", switch)];

    let owned = describe_owned(snapshot, settings);
    let tracked = describe_tracked(snapshot, settings);
    if !owned.is_empty() {
        page.push(build_text(&owned));
    }
    if !tracked.is_empty() {
        page.extend([build_divider(), build_text(&tracked)]);
    }

    let mutable_items = list_mutable(snapshot, settings);
    if !mutable_items.is_empty() {
        page.push(build_text("**Muted**"));
        page.push(build_item_select(
            "items:items:mute",
            "None",
            mutable_items
                .iter()
                .map(|(item_id, name)| (*item_id, name.as_str())),
            |item_id| settings.is_muted(item_id),
        ));
    }
    if !settings.tracked_items.is_empty() {
        page.push(build_text("**Tracked**"));
        page.push(build_item_select(
            "items:items:keep",
            "None",
            settings
                .tracked_items
                .iter()
                .map(|(item_id, name)| (*item_id, name.as_str())),
            |_| true,
        ));
    }
    let track_button = build_button("Track an item", BLUE, "items:items:ask_track");
    page.push(build_row(&[track_button]));

    page
}

pub fn build_track_form() -> Value {
    build_form(
        "items:items:track",
        "Track an item",
        &[("Name or short name", String::new())],
    )
}

fn build_match_buttons(matches: &[(u64, String)]) -> Vec<Value> {
    let buttons: Vec<Value> = matches
        .iter()
        .take(MAX_MATCHES)
        .map(|(item_id, name)| build_button(name, GRAY, &format!("items:items:track_id:{item_id}")))
        .collect();

    buttons.chunks(MAX_BUTTONS_PER_ROW).map(build_row).collect()
}

fn track(
    settings: &mut Settings,
    snapshot: &mut Snapshot,
    values: &ItemValues,
    item_id: u64,
) -> Result<(), Box<dyn Error>> {
    if settings.tracked_items.len() == MAX_TRACKED_ITEMS {
        return Err(format!("You can track up to {MAX_TRACKED_ITEMS} items").into());
    }

    let name = read_name(values, item_id).ok_or("Try again in a minute")?;
    settings.tracked_items.insert(item_id, name.to_string());
    snapshot.start_watching(item_id, values);

    Ok(())
}

fn search_and_track(
    settings: &mut Settings,
    snapshot: &mut Snapshot,
    values: &ItemValues,
    search: &str,
) -> Result<Vec<Value>, Box<dyn Error>> {
    let matches = find_matches(values, search);

    match matches.as_slice() {
        [] => Err(format!("No item matches \"{search}\"").into()),
        [(item_id, _)] => {
            track(settings, snapshot, values, *item_id)?;
            Ok(Vec::new())
        }
        _ => Ok(build_match_buttons(&matches)),
    }
}

fn change_settings(
    action: &Action,
    settings: &mut Settings,
    snapshot: &mut Snapshot,
    values: &ItemValues,
) -> Result<Vec<Value>, Box<dyn Error>> {
    let is_chosen = |item_id: u64| action.values.contains(&item_id.to_string());

    match action.name.as_str() {
        SWITCH => settings.is_enabled = !settings.is_enabled,
        "mute" => {
            for (item_id, _) in list_mutable(snapshot, settings) {
                settings.switch_item(item_id, !is_chosen(item_id));
            }
        }
        "keep" => {
            settings
                .tracked_items
                .retain(|item_id, _| is_chosen(*item_id));
            settings.forget_old_mutes(snapshot);
        }
        "track" => {
            let search = action.values.first().ok_or("Enter a name")?;
            return search_and_track(settings, snapshot, values, search);
        }
        "track_id" => track(settings, snapshot, values, action.argument.parse()?)?,
        _ => return Err("Unknown button".into()),
    }

    Ok(Vec::new())
}

pub fn run_action(
    action: &Action,
    database: &SqlStorage,
    values: &ItemValues,
) -> Result<Vec<Value>, Box<dyn Error>> {
    let mut settings: Settings = load_settings(database, FEATURE)?;
    let mut snapshot = Snapshot::load(database)?;

    let extra_parts = change_settings(action, &mut settings, &mut snapshot, values)?;
    save_settings(database, FEATURE, &settings)?;
    snapshot.save(database)?;

    Ok(extra_parts)
}

#[cfg(test)]
#[path = "tests/items_menu.rs"]
mod tests;
