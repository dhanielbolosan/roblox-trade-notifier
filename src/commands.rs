//! Shared pieces for building and reading slash commands.
//!
//! Each feature uses these to describe its own commands, so they all look
//! and work the same way.

use serde_json::{Value, json};

const SUBCOMMAND: u8 = 1;
const TEXT: u8 = 3;
const WHOLE_NUMBER: u8 = 4;

pub struct Reply {
    pub title: String,
    pub text: String,
    pub color: u32,
}

pub fn build_subcommand(name: &str, description: &str, options: &[Value]) -> Value {
    json!({ "type": SUBCOMMAND, "name": name, "description": description, "options": options })
}

pub fn build_choice(name: &str, description: &str, choices: &[(&str, &str)]) -> Value {
    let choices: Vec<Value> = choices
        .iter()
        .map(|(label, value)| json!({ "name": label, "value": value }))
        .collect();

    json!({
        "type": TEXT,
        "name": name,
        "description": description,
        "required": true,
        "choices": choices,
    })
}

pub fn build_text(name: &str, description: &str) -> Value {
    json!({ "type": TEXT, "name": name, "description": description, "required": false })
}

pub fn build_search(name: &str, description: &str, is_required: bool) -> Value {
    json!({
        "type": TEXT,
        "name": name,
        "description": description,
        "required": is_required,
        "autocomplete": true,
    })
}

pub fn build_number(
    name: &str,
    description: &str,
    (minimum, maximum): (i64, i64),
    is_required: bool,
) -> Value {
    json!({
        "type": WHOLE_NUMBER,
        "name": name,
        "description": description,
        "required": is_required,
        "min_value": minimum,
        "max_value": maximum,
    })
}

pub fn read_subcommand(command: &Value) -> Option<(&str, Vec<(&str, &Value)>)> {
    let subcommand = command["options"].get(0)?;
    let values = subcommand["options"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|option| Some((option["name"].as_str()?, &option["value"])))
        .collect();

    Some((subcommand["name"].as_str()?, values))
}

pub fn describe_switch(is_on: bool) -> &'static str {
    if is_on { "on" } else { "off" }
}
