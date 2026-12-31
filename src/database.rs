//! Creates the tables in Cloudflare's SQLite database, and saves settings.
//!
//! Every feature keeps its own table in this one database. They share the
//! settings table, where each feature has one row.

use std::error::Error;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use worker::SqlStorage;

pub const CREATE_TABLES: &str = "
    CREATE TABLE IF NOT EXISTS deals (
        message_id TEXT PRIMARY KEY,
        item_key TEXT NOT NULL,
        item_name TEXT NOT NULL,
        price INTEGER NOT NULL,
        rap INTEGER NOT NULL,
        deal_percent INTEGER NOT NULL,
        compared_to TEXT NOT NULL,
        listed_at INTEGER NOT NULL,
        status TEXT NOT NULL DEFAULT 'active',
        ended_at INTEGER,
        noticed_at INTEGER
    );
    CREATE INDEX IF NOT EXISTS deals_by_status ON deals (status, noticed_at);

    CREATE TABLE IF NOT EXISTS phone_alerts (
        item_key TEXT PRIMARY KEY,
        listed_at INTEGER NOT NULL
    );

    CREATE TABLE IF NOT EXISTS trade_phone_alerts (
        trade_id TEXT PRIMARY KEY
    );

    CREATE TABLE IF NOT EXISTS ad_alerts (
        alert_key TEXT PRIMARY KEY,
        alerted_at INTEGER NOT NULL
    );

    CREATE TABLE IF NOT EXISTS settings (
        feature TEXT PRIMARY KEY,
        options TEXT NOT NULL
    );
";

#[derive(Deserialize)]
struct SettingsRow {
    options: String,
}

pub fn create_tables(database: &SqlStorage) -> worker::Result<()> {
    database.exec(CREATE_TABLES, None)?;

    Ok(())
}

pub fn load_settings<FeatureSettings: DeserializeOwned + Default>(
    database: &SqlStorage,
    feature: &str,
) -> Result<FeatureSettings, Box<dyn Error>> {
    let rows: Vec<SettingsRow> = database
        .exec(
            "SELECT options FROM settings WHERE feature = ?",
            vec![feature.into()],
        )?
        .to_array()?;

    match rows.first() {
        Some(row) => Ok(serde_json::from_str(&row.options)?),
        None => Ok(FeatureSettings::default()),
    }
}

pub fn save_settings<FeatureSettings: Serialize>(
    database: &SqlStorage,
    feature: &str,
    settings: &FeatureSettings,
) -> Result<(), Box<dyn Error>> {
    database.exec(
        "INSERT OR REPLACE INTO settings (feature, options) VALUES (?, ?)",
        vec![feature.into(), serde_json::to_string(settings)?.into()],
    )?;

    Ok(())
}
