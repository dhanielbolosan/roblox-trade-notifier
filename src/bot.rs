//! Answers slash commands.
//!
//! Discord sends each command as a web request, signed so nobody can fake one.
//! Each feature describes its own commands. This file registers them with
//! Discord, passes each one to the right feature, and builds the reply.
//! Only the bot's owner can use them, and only they see the replies.

use std::error::Error;
use ed25519_dalek::{Signature, VerifyingKey};
use serde::Deserialize;
use serde_json::{Value, json};
use worker::{Method, SqlStorage};
use crate::commands::Reply;
use crate::database::{load_settings, save_settings};
use crate::rolimons::ItemValues;
use crate::{deals, extension, items, trades, web};

const APPLICATIONS_URL: &str = "https://discord.com/api/v10/applications";
const REGISTERED_COMMANDS: &str = "registered_commands";
const ERROR_COLOR: u32 = 0xf23f43;
const PING: u64 = 1;
const PONG: u64 = 1;
const MESSAGE: u64 = 4;
const SEARCH: u64 = 4;
const SUGGESTIONS: u64 = 8;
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

fn error_reply(reason: &str) -> Reply {
    Reply {
        title: "That didn't work".to_string(),
        text: reason.to_string(),
        color: ERROR_COLOR,
    }
}

fn is_owner(interaction: &Value, owner_id: &str) -> bool {
    let server_user = &interaction["member"]["user"]["id"];
    let direct_message_user = &interaction["user"]["id"];

    server_user == owner_id || direct_message_user == owner_id
}

async fn run_feature_command(
    command: &Value,
    database: &SqlStorage,
    roblox_cookie: Option<&str>,
    item_values: &ItemValues,
) -> Result<Reply, Box<dyn Error>> {
    match command["name"].as_str() {
        Some(deals::FEATURE) => deals::run_command(command, database, roblox_cookie).await,
        Some(trades::FEATURE) => trades::run_command(command, database),
        Some(items::FEATURE) => items::run_command(command, database, item_values),
        Some(extension::FEATURE) => extension::run_command(command, database),
        _ => Err("Unknown command".into()),
    }
}

fn suggest(
    interaction: &Value,
    owner_id: &str,
    database: &SqlStorage,
    item_values: &ItemValues,
) -> Value {
    let suggestions = if is_owner(interaction, owner_id) {
        items::suggest_items(&interaction["data"], database, item_values).unwrap_or_default()
    } else {
        Vec::new()
    };

    json!({ "type": SUGGESTIONS, "data": { "choices": suggestions } })
}

pub async fn answer(
    interaction: &Value,
    owner_id: &str,
    database: &SqlStorage,
    roblox_cookie: Option<&str>,
    item_values: &ItemValues,
) -> Value {
    if interaction["type"] == SEARCH {
        return suggest(interaction, owner_id, database, item_values);
    }

    let reply = if is_owner(interaction, owner_id) {
        run_feature_command(&interaction["data"], database, roblox_cookie, item_values)
            .await
            .unwrap_or_else(|error| error_reply(&error.to_string()))
    } else {
        error_reply("Only the bot's owner can use this")
    };

    json!({
        "type": MESSAGE,
        "data": {
            "flags": PRIVATE_FLAG,
            "embeds": [{
                "title": reply.title,
                "description": reply.text,
                "color": reply.color,
            }],
        },
    })
}

pub async fn register_commands(
    database: &SqlStorage,
    bot_token: &str,
) -> Result<(), Box<dyn Error>> {
    let commands = json!([
        deals::build_command(),
        trades::build_command(),
        items::build_command(),
        extension::build_command(),
    ]);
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
