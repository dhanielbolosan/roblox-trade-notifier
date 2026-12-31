//! The `/ads`, `/ad post` and `/ad auto` commands.
//!
//! Discord asks for your saved ads while you type, so you can pick one.

use std::error::Error;
use serde_json::{Value, json};
use worker::SqlStorage;
use super::FEATURE;
use super::my_ads_settings::Settings;
use crate::database::load_settings;
use crate::menu::{Action, OPEN};
use crate::rolimons::ItemValues;

const SUBCOMMAND: u8 = 1;
const TEXT_OPTION: u8 = 3;
const MAX_CHOICE_LENGTH: usize = 100;

pub fn build_commands() -> Vec<Value> {
    let build_subcommand = |name: &str, description: &str| {
        json!({
            "type": SUBCOMMAND,
            "name": name,
            "description": description,
            "options": [{
                "type": TEXT_OPTION,
                "name": "ad",
                "description": "Your saved ad",
                "required": true,
                "autocomplete": true,
            }],
        })
    };

    vec![
        json!({ "name": "ads", "description": "Your trade ads" }),
        json!({
            "name": "ad",
            "description": "Post a trade ad",
            "options": [
                build_subcommand("post", "Post it now, or when your timer is up"),
                build_subcommand("auto", "Turn automatic posting on or off"),
            ],
        }),
    ]
}

fn read_typed_text(data: &Value) -> &str {
    data["options"][0]["options"][0]["value"]
        .as_str()
        .unwrap_or_default()
}

fn find_ads(settings: &Settings, values: &ItemValues, search: &str) -> Vec<(u64, String)> {
    let search = search.trim().to_lowercase();

    settings
        .ads
        .iter()
        .map(|ad| (ad.id, ad.describe_want(values)))
        .filter(|(_, name)| name.to_lowercase().contains(&search))
        .collect()
}

pub fn build_choices(
    data: &Value,
    database: &SqlStorage,
    values: &ItemValues,
) -> Result<Vec<Value>, Box<dyn Error>> {
    let settings: Settings = load_settings(database, FEATURE)?;

    Ok(find_ads(&settings, values, read_typed_text(data))
        .into_iter()
        .map(|(ad_id, name)| {
            let short_name: String = name.chars().take(MAX_CHOICE_LENGTH).collect();
            json!({ "name": short_name, "value": ad_id.to_string() })
        })
        .collect())
}

fn choose_action(
    data: &Value,
    settings: &Settings,
    values: &ItemValues,
) -> Result<Action, Box<dyn Error>> {
    let mut action = Action {
        page: FEATURE.to_string(),
        feature: FEATURE.to_string(),
        name: OPEN.to_string(),
        argument: String::new(),
        values: Vec::new(),
        fields: Vec::new(),
    };
    if data["name"] == "ads" {
        return Ok(action);
    }

    let typed_text = read_typed_text(data);
    let is_saved = |ad_id: u64| settings.ads.iter().any(|ad| ad.id == ad_id);
    let ad_id = match typed_text.parse().ok().filter(|ad_id| is_saved(*ad_id)) {
        Some(ad_id) => ad_id,
        None => match find_ads(settings, values, typed_text).as_slice() {
            [(ad_id, _)] => *ad_id,
            _ => return Err("Pick one of your saved ads".into()),
        },
    };
    action.name = data["options"][0]["name"]
        .as_str()
        .ok_or("Unknown command")?
        .to_string();
    action.argument = ad_id.to_string();

    Ok(action)
}

pub fn read_command(
    data: &Value,
    database: &SqlStorage,
    values: &ItemValues,
) -> Result<Action, Box<dyn Error>> {
    let settings: Settings = load_settings(database, FEATURE)?;

    choose_action(data, &settings, values)
}

#[cfg(test)]
#[path = "tests/my_ads_command.rs"]
mod tests;
