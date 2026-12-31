//! The switch for trade alerts, and the setting it changes.

use std::error::Error;
use serde::{Deserialize, Serialize};
use worker::SqlStorage;
use super::FEATURE;
use crate::database::{load_settings, save_settings};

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

pub fn switch(database: &SqlStorage) -> Result<(), Box<dyn Error>> {
    let settings = Settings {
        is_enabled: !is_enabled(database)?,
    };

    save_settings(database, FEATURE, &settings)
}
