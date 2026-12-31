//! Answers `/menu` and every button in it.
//!
//! Discord sends each command and click as a web request, signed so nobody can
//! fake one. Each feature builds its own page. This file shows the right one
//! and passes clicks to the right feature.
//! Only the bot's owner can use it, and only they see it.

use std::error::Error;
use ed25519_dalek::{Signature, VerifyingKey};
use serde::Deserialize;
use serde_json::{Value, json};
use worker::{Method, SqlStorage};
use crate::database::{load_settings, save_settings};
use crate::discord::{CONTAINER, USES_COMPONENTS_FLAG};
use crate::menu::{
    Action, BLUE, GRAY, HOME, OPEN, SWITCH, build_button, build_divider, build_row, build_section,
    build_setting, build_switch, build_text,
};
use crate::rolimons::ItemValues;
use crate::{ads, deals, extension, items, trades, web};

const APPLICATIONS_URL: &str = "https://discord.com/api/v10/applications";
const REGISTERED_COMMANDS: &str = "registered_commands";
const MENU_COLOR: u32 = 0x0084dd;
const COMMAND: u64 = 2;
const PING: u64 = 1;
const PONG: u64 = 1;
const MESSAGE: u64 = 4;
const UPDATED_MESSAGE: u64 = 7;
const FORM: u64 = 9;
const PRIVATE_FLAG: u64 = 1 << 6;

#[derive(Deserialize)]
struct Application {
    id: String,
}

fn read_hex<const LENGTH: usize>(text: &str) -> Option<[u8; LENGTH]> {
    if text.len() != LENGTH * 2 {
        return None;
    }

    let bytes: Option<Vec<u8>> = (0..text.len())
        .step_by(2)
        .map(|position| u8::from_str_radix(text.get(position..position + 2)?, 16).ok())
        .collect();

    bytes?.try_into().ok()
}

pub fn is_from_discord(public_key: &str, signature: &str, signed_text: &str) -> bool {
    let (Some(public_key), Some(signature)) = (read_hex(public_key), read_hex(signature)) else {
        return false;
    };

    VerifyingKey::from_bytes(&public_key).is_ok_and(|public_key| {
        public_key
            .verify_strict(signed_text.as_bytes(), &Signature::from_bytes(&signature))
            .is_ok()
    })
}

pub fn is_ping(interaction: &Value) -> bool {
    interaction["type"] == PING
}

pub fn build_pong() -> Value {
    json!({ "type": PONG })
}

fn is_owner(interaction: &Value, owner_id: &str) -> bool {
    let server_user = &interaction["member"]["user"]["id"];
    let direct_message_user = &interaction["user"]["id"];

    server_user == owner_id || direct_message_user == owner_id
}

fn build_home(database: &SqlStorage) -> Result<Vec<Value>, Box<dyn Error>> {
    let extension_text = format!("**Extension**\n-# {}", extension::summarize(database)?);

    Ok(vec![
        build_setting(
            "Deals",
            &deals::summarize(database)?,
            build_switch(deals::is_enabled(database)?, "home:deals:switch"),
        ),
        build_section(
            "**Trades**",
            build_switch(trades::is_enabled(database)?, "home:trades:switch"),
        ),
        build_setting(
            "Items",
            &items::summarize(database)?,
            build_switch(items::is_enabled(database)?, "home:items:switch"),
        ),
        build_setting(
            "Trade ads",
            &ads::summarize(database)?,
            build_switch(ads::is_enabled(database)?, "home:ads:switch"),
        ),
        build_text(&extension_text),
        build_divider(),
        build_row(&[
            build_button("Deals", BLUE, "deals:menu:open"),
            build_button("Items", BLUE, "items:menu:open"),
            build_button("Trade ads", BLUE, "ads:menu:open"),
            build_button("Extension", BLUE, "extension:menu:open"),
        ]),
    ])
}

fn build_page(page: &str, database: &SqlStorage) -> Result<Vec<Value>, Box<dyn Error>> {
    match page {
        deals::FEATURE => deals::build_page(database),
        items::FEATURE => items::build_page(database),
        ads::FEATURE => ads::build_page(database),
        extension::FEATURE => extension::build_page(database),
        _ => build_home(database),
    }
}

fn build_form(action: &Action, database: &SqlStorage) -> Result<Option<Value>, Box<dyn Error>> {
    match action.name.as_str() {
        "ask_percent" | "ask_budget" => Ok(Some(deals::build_form(&action.name, database)?)),
        "ask_profit" | "ask_max_win" => Ok(Some(ads::build_form(action, database)?)),
        "ask_track" => Ok(Some(items::build_track_form())),
        _ => Ok(None),
    }
}

async fn run_action(
    action: &Action,
    database: &SqlStorage,
    roblox_cookie: Option<&str>,
    item_values: &ItemValues,
) -> Result<Vec<Value>, Box<dyn Error>> {
    match (action.feature.as_str(), action.name.as_str()) {
        (_, OPEN) => {}
        (deals::FEATURE, _) => deals::run_action(action, database, roblox_cookie).await?,
        (trades::FEATURE, SWITCH) => trades::switch(database)?,
        (items::FEATURE, _) => return items::run_action(action, database, item_values),
        (ads::FEATURE, _) => ads::run_action(action, database)?,
        (extension::FEATURE, _) => extension::run_action(action, database)?,
        _ => return Err("Unknown button".into()),
    }

    Ok(Vec::new())
}

fn build_menu(kind: u64, parts: &[Value]) -> Value {
    json!({
        "type": kind,
        "data": {
            "flags": PRIVATE_FLAG | USES_COMPONENTS_FLAG,
            "components": [{
                "type": CONTAINER,
                "accent_color": MENU_COLOR,
                "components": parts,
            }],
        },
    })
}

async fn answer_click(
    interaction: &Value,
    database: &SqlStorage,
    roblox_cookie: Option<&str>,
    item_values: &ItemValues,
) -> Result<Value, Box<dyn Error>> {
    let action = Action::read(&interaction["data"]).ok_or("Unknown button")?;
    if let Some(form) = build_form(&action, database)? {
        return Ok(json!({ "type": FORM, "data": form }));
    }

    let extra_parts = run_action(&action, database, roblox_cookie, item_values)
        .await
        .unwrap_or_else(|error| vec![build_text(&format!("⚠️ {error}"))]);
    let mut parts = build_page(&action.page, database)?;
    parts.extend(extra_parts);
    if action.page != HOME {
        let back_button = build_button("Back", GRAY, "home:menu:open");
        parts.extend([build_divider(), build_row(&[back_button])]);
    }

    Ok(build_menu(UPDATED_MESSAGE, &parts))
}

pub async fn answer(
    interaction: &Value,
    owner_id: &str,
    database: &SqlStorage,
    roblox_cookie: Option<&str>,
    item_values: &ItemValues,
) -> Value {
    if !is_owner(interaction, owner_id) {
        let refusal = build_text("Only the bot's owner can use this");
        return build_menu(MESSAGE, &[refusal]);
    }

    let answer = if interaction["type"] == COMMAND {
        build_home(database).map(|parts| build_menu(MESSAGE, &parts))
    } else {
        answer_click(interaction, database, roblox_cookie, item_values).await
    };

    answer.unwrap_or_else(|error| build_menu(MESSAGE, &[build_text(&format!("⚠️ {error}"))]))
}

pub async fn register_commands(
    database: &SqlStorage,
    bot_token: &str,
) -> Result<(), Box<dyn Error>> {
    let commands = json!([{ "name": "menu", "description": "All your settings" }]);
    let registered_commands: Value = load_settings(database, REGISTERED_COMMANDS)?;
    if commands == registered_commands {
        return Ok(());
    }

    let authorization = format!("Bot {bot_token}");
    let headers = [("Authorization", authorization.as_str())];
    let application: Application =
        web::fetch_json(&format!("{APPLICATIONS_URL}/@me"), &headers).await?;
    let commands_url = format!("{APPLICATIONS_URL}/{}/commands", application.id);
    let mut response = web::send_json(Method::Put, &commands_url, &headers, &commands).await?;
    if !web::is_success(&response) {
        return Err(response.text().await?.into());
    }

    save_settings(database, REGISTERED_COMMANDS, &commands)
}

#[cfg(test)]
#[path = "tests/bot.rs"]
mod tests;
