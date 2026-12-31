//! The trade ads page of the menu, where you set what you want for each item.

use std::error::Error;
use serde_json::Value;
use worker::SqlStorage;
use super::FEATURE;
use super::ads_settings::Settings;
use crate::database::{load_settings, save_settings};
use crate::items::{OwnedItem, list_owned_items};
use crate::menu::{
    Action, GRAY, MAX_OPTIONS, SWITCH, build_button, build_form as build_menu_form,
    build_item_select, build_rows, build_section, build_switch, build_text, read_number,
};
use crate::picture::format_robux;

const OFF: &str = "off";
const MAX_WIN_LIMIT_PERCENT: i64 = 1000;
const MAX_PROFIT_ROBUX: i64 = 1_000_000_000;

fn format_profit(profit: i64) -> String {
    let sign = if profit < 0 { "-" } else { "+" };

    format!("{sign}{}", format_robux(profit.abs()))
}

fn read_profit(text: &str) -> Result<Option<i64>, Box<dyn Error>> {
    if text.trim().eq_ignore_ascii_case(OFF) {
        return Ok(None);
    }

    match read_number(text) {
        Some(profit) if profit.abs() <= MAX_PROFIT_ROBUX => Ok(Some(profit)),
        _ => Err("Enter a number like 3000 or -1000, or off".into()),
    }
}

fn read_max_win(text: &str) -> Result<Option<i64>, Box<dyn Error>> {
    if text.trim().eq_ignore_ascii_case(OFF) {
        return Ok(None);
    }

    match read_number(text) {
        Some(percent @ 1..=MAX_WIN_LIMIT_PERCENT) => Ok(Some(percent)),
        _ => Err(format!("Enter a percent from 1 to {MAX_WIN_LIMIT_PERCENT}, or off").into()),
    }
}

fn format_max_win(settings: &Settings) -> String {
    match settings.max_win_percent {
        Some(percent) => format!("{percent}%"),
        None => OFF.to_string(),
    }
}

fn describe_item(item: &OwnedItem, settings: &Settings) -> String {
    let downgrade = match settings.minimum_profits.get(&item.id) {
        Some(profit) => format!(" ⬇️ **{}**", format_profit(*profit)),
        None => String::new(),
    };
    let upgrade = if settings.upgrade_ids.contains(&item.id) {
        " ⬆️"
    } else {
        ""
    };
    let off = if settings.is_on(item.id) { "" } else { " Off" };
    let mute = if item.is_muted { " 🔕" } else { "" };
    let hold = if item.tradable_count == 0 { " ⏳" } else { "" };

    format!("{}{mute}{hold}{downgrade}{upgrade}{off}", item.name)
}

fn change_setting(settings: &mut Settings, action: &Action) -> Result<(), Box<dyn Error>> {
    match action.name.as_str() {
        SWITCH => settings.is_enabled = !settings.is_enabled,
        "max_win" => {
            settings.max_win_percent =
                read_max_win(action.values.first().ok_or("Enter a percent")?)?;
        }
        "profit" => {
            let item_id = action.argument.parse()?;
            match read_profit(action.values.first().ok_or("Enter a number")?)? {
                Some(profit) => settings.minimum_profits.insert(item_id, profit),
                None => settings.minimum_profits.remove(&item_id),
            };
        }
        "upgrades" => {
            settings.upgrade_ids = action
                .values
                .iter()
                .filter_map(|item_id| item_id.parse().ok())
                .collect();
        }
        _ => return Err("Unknown button".into()),
    }

    Ok(())
}

pub fn summarize(database: &SqlStorage) -> Result<String, Box<dyn Error>> {
    let settings: Settings = load_settings(database, FEATURE)?;
    let owned_items = list_owned_items(database)?;
    let on_count = owned_items
        .iter()
        .filter(|item| settings.is_on(item.id))
        .count();

    Ok(format!("{on_count} of {} items", owned_items.len()))
}

pub fn build_page(database: &SqlStorage) -> Result<Vec<Value>, Box<dyn Error>> {
    let settings: Settings = load_settings(database, FEATURE)?;
    let owned_items = list_owned_items(database)?;
    let switch = build_switch(settings.is_enabled, "ads:ads:switch");
    let mut page = vec![build_section("## Trade ads", switch)];
    if owned_items.is_empty() {
        return Ok(page);
    }

    page.push(build_section(
        &format!("**Max win** {}", format_max_win(&settings)),
        build_button("Edit", GRAY, "ads:ads:ask_max_win"),
    ));
    let lines: Vec<String> = owned_items
        .iter()
        .map(|item| describe_item(item, &settings))
        .collect();
    let buttons: Vec<Value> = owned_items
        .iter()
        .take(MAX_OPTIONS)
        .map(|item| build_button(&item.name, GRAY, &format!("ads:ads:ask_profit:{}", item.id)))
        .collect();
    page.push(build_text(&lines.join("\n")));
    page.push(build_text("**Downgrades**"));
    page.extend(build_rows(&buttons));
    page.push(build_text("**Upgrades**"));
    page.push(build_item_select(
        "ads:ads:upgrades",
        "None",
        owned_items.iter().map(|item| (item.id, item.name.as_str())),
        |item_id| settings.upgrade_ids.contains(&item_id),
    ));

    Ok(page)
}

pub fn build_form(action: &Action, database: &SqlStorage) -> Result<Value, Box<dyn Error>> {
    let settings: Settings = load_settings(database, FEATURE)?;
    if action.name == "ask_max_win" {
        return Ok(build_menu_form(
            "ads:ads:max_win",
            "Max win",
            &[("Percent, or off", format_max_win(&settings))],
        ));
    }

    let item_id: u64 = action.argument.parse()?;
    let owned_items = list_owned_items(database)?;
    let item = owned_items
        .iter()
        .find(|item| item.id == item_id)
        .ok_or("You don't own that anymore")?;
    let profit = match settings.minimum_profits.get(&item_id) {
        Some(profit) => format_profit(*profit),
        None => OFF.to_string(),
    };

    Ok(build_menu_form(
        &format!("ads:ads:profit:{item_id}"),
        &item.name,
        &[("Least profit, or off", profit)],
    ))
}

pub fn run_action(action: &Action, database: &SqlStorage) -> Result<(), Box<dyn Error>> {
    let mut settings: Settings = load_settings(database, FEATURE)?;
    change_setting(&mut settings, action)?;

    save_settings(database, FEATURE, &settings)
}

#[cfg(test)]
#[path = "tests/ads_menu.rs"]
mod tests;
