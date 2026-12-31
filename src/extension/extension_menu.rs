//! The extension page of the menu, where you pick which parts are shown.

use std::error::Error;
use serde_json::Value;
use worker::SqlStorage;
use super::FEATURE;
use super::extension_settings::{PARTS, Settings};
use crate::database::{load_settings, save_settings};
use crate::menu::{Action, SelectOption, build_select, build_text};

fn hide_unchosen_parts(settings: &mut Settings, shown_parts: &[String]) {
    settings.hidden_parts = PARTS
        .iter()
        .map(|(part, _)| part.to_string())
        .filter(|part| !shown_parts.contains(part))
        .collect();
}

pub fn summarize(database: &SqlStorage) -> Result<String, Box<dyn Error>> {
    let settings: Settings = load_settings(database, FEATURE)?;
    let shown_count = PARTS
        .iter()
        .filter(|(part, _)| settings.is_shown(part))
        .count();

    Ok(format!("{shown_count} of {} parts", PARTS.len()))
}

pub fn build_page(database: &SqlStorage) -> Result<Vec<Value>, Box<dyn Error>> {
    let settings: Settings = load_settings(database, FEATURE)?;
    let options = PARTS.map(|(part, label)| SelectOption {
        label: label.to_string(),
        value: part.to_string(),
        is_chosen: settings.is_shown(part),
    });

    Ok(vec![
        build_text("## Extension"),
        build_select("extension:extension:show", "Nothing shown", &options),
    ])
}

pub fn run_action(action: &Action, database: &SqlStorage) -> Result<(), Box<dyn Error>> {
    if action.name != "show" {
        return Err("Unknown button".into());
    }

    let mut settings: Settings = load_settings(database, FEATURE)?;
    hide_unchosen_parts(&mut settings, &action.values);

    save_settings(database, FEATURE, &settings)
}

#[cfg(test)]
#[path = "tests/extension_menu.rs"]
mod tests;
