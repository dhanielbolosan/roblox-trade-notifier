//! The `/extension` commands, which show or hide parts of the extension.

use std::error::Error;
use serde_json::{Value, json};
use worker::SqlStorage;
use super::FEATURE;
use super::extension_settings::{PARTS, Settings};
use crate::commands::{Reply, build_choice, build_subcommand, describe_switch, read_subcommand};
use crate::database::{load_settings, save_settings};

const REPLY_COLOR: u32 = 0xeb459e;

fn describe_settings(settings: &Settings) -> String {
    let lines: Vec<String> = PARTS
        .iter()
        .map(|(part, label)| format!("**{label}:** {}", describe_switch(settings.is_shown(part))))
        .collect();

    format!(
        "{}\n-# Refresh open Roblox pages about a minute after a change.",
        lines.join("\n")
    )
}

fn switch_part(settings: &mut Settings, name: &str, part: &str) -> Result<String, Box<dyn Error>> {
    let (part, label) = PARTS
        .iter()
        .find(|(known_part, _)| *known_part == part)
        .ok_or("Unknown part")?;
    settings.switch(part, name == "on");

    Ok(format!("{label}: {name}"))
}

pub fn build_command() -> Value {
    let choices = PARTS.map(|(part, label)| (label, part));
    let part = build_choice("part", "Which part of the extension", &choices);

    json!({
        "name": FEATURE,
        "description": "Browser extension settings",
        "options": [
            build_subcommand("on", "Show a part of the extension", std::slice::from_ref(&part)),
            build_subcommand("off", "Hide a part of the extension", std::slice::from_ref(&part)),
            build_subcommand("show", "See your extension settings", &[]),
        ],
    })
}

pub fn run_command(command: &Value, database: &SqlStorage) -> Result<Reply, Box<dyn Error>> {
    let mut settings: Settings = load_settings(database, FEATURE)?;
    let (name, values) = read_subcommand(command).ok_or("Unknown command")?;

    let title = match (name, values.first()) {
        ("show", _) => "Extension settings".to_string(),
        ("on" | "off", Some((_, part))) => {
            switch_part(&mut settings, name, part.as_str().unwrap_or_default())?
        }
        _ => return Err("Unknown command".into()),
    };
    save_settings(database, FEATURE, &settings)?;

    Ok(Reply {
        title,
        text: describe_settings(&settings),
        color: REPLY_COLOR,
    })
}

#[cfg(test)]
#[path = "tests/extension_commands.rs"]
mod tests;
