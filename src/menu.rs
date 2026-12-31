//! Shared pieces for building the `/menu` pages and reading what you clicked.
//!
//! Discord sends back the ID of the button you clicked. Ours say which page
//! to show next, which feature to change, and how, like `home:deals:switch`.

use serde_json::{Value, json};
use crate::discord::{ACTION_ROW, BUTTON, TEXT};

const SELECT: u8 = 3;
const TEXT_INPUT: u8 = 4;
const SECTION: u8 = 9;
const DIVIDER: u8 = 14;
const LABEL: u8 = 18;
const SHORT_INPUT: u8 = 1;
const MAX_BUTTONS_PER_ROW: usize = 5;

pub const BLUE: u8 = 1;
pub const GRAY: u8 = 2;
pub const GREEN: u8 = 3;
pub const RED: u8 = 4;
pub const MAX_OPTIONS: usize = 25;
pub const HOME: &str = "home";
pub const OPEN: &str = "open";
pub const SWITCH: &str = "switch";

#[derive(Debug, PartialEq)]
pub struct Action {
    pub page: String,
    pub feature: String,
    pub name: String,
    pub argument: String,
    pub values: Vec<String>,
    pub fields: Vec<Vec<String>>,
}

pub struct SelectOption {
    pub label: String,
    pub value: String,
    pub is_chosen: bool,
}

fn read_texts(texts: &Value) -> Vec<String> {
    let listed_texts = texts.as_array().into_iter().flatten();

    listed_texts
        .chain([texts])
        .filter_map(Value::as_str)
        .map(str::to_string)
        .collect()
}

fn read_fields(data: &Value) -> Vec<Vec<String>> {
    let form_fields = data["components"].as_array().into_iter().flatten();

    form_fields
        .map(|field| &field["component"])
        .map(|component| {
            [&component["values"], &component["value"]]
                .map(read_texts)
                .concat()
        })
        .collect()
}

impl Action {
    pub fn read(data: &Value) -> Option<Action> {
        let fields = read_fields(data);
        let mut id_parts = data["custom_id"].as_str()?.split(':').map(str::to_string);

        Some(Action {
            page: id_parts.next()?,
            feature: id_parts.next()?,
            name: id_parts.next()?,
            argument: id_parts.next().unwrap_or_default(),
            values: [read_texts(&data["values"]), fields.concat()].concat(),
            fields,
        })
    }
}

pub fn read_number(text: &str) -> Option<i64> {
    text.replace([',', ' ', '%'], "").parse().ok()
}

pub fn build_text(text: &str) -> Value {
    json!({ "type": TEXT, "content": text })
}

pub fn build_divider() -> Value {
    json!({ "type": DIVIDER })
}

pub fn build_button(label: &str, color: u8, id: &str) -> Value {
    json!({ "type": BUTTON, "style": color, "label": label, "custom_id": id })
}

pub fn build_switch(is_on: bool, id: &str) -> Value {
    if is_on {
        build_button("On", GREEN, id)
    } else {
        build_button("Off", GRAY, id)
    }
}

pub fn build_row(buttons: &[Value]) -> Value {
    json!({ "type": ACTION_ROW, "components": buttons })
}

pub fn build_rows(buttons: &[Value]) -> Vec<Value> {
    buttons.chunks(MAX_BUTTONS_PER_ROW).map(build_row).collect()
}

pub fn build_section(text: &str, button: Value) -> Value {
    json!({ "type": SECTION, "components": [build_text(text)], "accessory": button })
}

pub fn build_setting(title: &str, summary: &str, button: Value) -> Value {
    build_section(&format!("**{title}**\n-# {summary}"), button)
}

fn build_options(options: &[SelectOption]) -> Vec<Value> {
    options
        .iter()
        .map(|option| {
            json!({ "label": option.label, "value": option.value, "default": option.is_chosen })
        })
        .collect()
}

pub fn build_select(id: &str, placeholder: &str, options: &[SelectOption]) -> Value {
    let choices = build_options(options);

    build_row(&[json!({
        "type": SELECT,
        "custom_id": id,
        "placeholder": placeholder,
        "min_values": 0,
        "max_values": choices.len(),
        "options": choices,
    })])
}

pub fn build_item_select<'names>(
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

fn build_label(label: &str, component: Value) -> Value {
    json!({ "type": LABEL, "label": label, "component": component })
}

pub fn build_form_text(label: &str, id: &str, text: &str, is_required: bool) -> Value {
    let mut input = json!({
        "type": TEXT_INPUT,
        "custom_id": id,
        "style": SHORT_INPUT,
        "required": is_required,
    });
    if !text.is_empty() {
        input["value"] = json!(text);
    }

    build_label(label, input)
}

pub fn build_form_select(
    label: &str,
    id: &str,
    options: &[SelectOption],
    min_choices: usize,
    max_choices: usize,
) -> Value {
    build_label(
        label,
        json!({
            "type": SELECT,
            "custom_id": id,
            "required": min_choices > 0,
            "min_values": min_choices,
            "max_values": max_choices.min(options.len()),
            "options": build_options(options),
        }),
    )
}

pub fn build_window(id: &str, title: &str, fields: &[Value]) -> Value {
    json!({ "custom_id": id, "title": title, "components": fields })
}

pub fn build_form(id: &str, title: &str, fields: &[(&str, String)]) -> Value {
    let inputs: Vec<Value> = fields
        .iter()
        .enumerate()
        .map(|(position, (label, text))| build_form_text(label, &position.to_string(), text, true))
        .collect();

    build_window(id, title, &inputs)
}

#[cfg(test)]
#[path = "tests/menu.rs"]
mod tests;
