//! The `/trades` commands, and the setting they change.

use std::error::Error;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use worker::SqlStorage;
use super::FEATURE;
use crate::commands::{Reply, build_subcommand, describe_switch, read_subcommand};
use crate::database::{load_settings, save_settings};

const REPLY_COLOR: u32 = 0xeb459e;

#[derive(Serialize, Deserialize)]
struct Settings {
    is_enabled: bool,
}

impl Default for Settings {
    fn default() -> Settings {
        Settings { is_enabled: true }
    }
}

pub fn is_enabled(database: &SqlStorage) -> Result<bool, Box<dyn Error>> {
    let settings: Settings = load_settings(database, FEATURE)?;

    Ok(settings.is_enabled)
}

pub fn build_command() -> Value {
    json!({
        "name": FEATURE,
        "description": "Trade alert settings",
        "options": [
            build_subcommand("on", "Turn trade alerts on", &[]),
            build_subcommand("off", "Turn trade alerts off", &[]),
            build_subcommand("show", "See your trade settings", &[]),
        ],
    })
}

pub fn run_command(command: &Value, database: &SqlStorage) -> Result<Reply, Box<dyn Error>> {
    let mut settings: Settings = load_settings(database, FEATURE)?;
    let (name, _) = read_subcommand(command).ok_or("Unknown command")?;

    let title = match name {
        "show" => "Trade settings".to_string(),
        "on" | "off" => {
            settings.is_enabled = name == "on";
            format!("Trade alerts are {name}")
        }
        _ => return Err("Unknown command".into()),
    };
    save_settings(database, FEATURE, &settings)?;

    Ok(Reply {
        title,
        text: format!("**Alerts:** {}", describe_switch(settings.is_enabled)),
        color: REPLY_COLOR,
    })
}
