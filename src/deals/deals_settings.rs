//! Your options for deal alerts, saved in the database.
//!
//! The `/deals` commands change them. The defaults below are used until then.

use std::error::Error;
use serde::{Deserialize, Serialize};
use worker::SqlStorage;
use super::FEATURE;
use crate::database::load_settings;
use crate::roblox;

#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CompareTo {
    Value,
    Rap,
}

#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Budget {
    Off,
    Balance,
    Robux(i64),
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub is_enabled: bool,
    pub minimum_deal_percent: i64,
    pub compare_to: CompareTo,
    pub minimum_price: i64,
    pub budget: Budget,
    pub valued_only: bool,
    pub skip_projected: bool,
    pub skip_lowering: bool,
    pub skip_unstable: bool,
}

impl Default for Settings {
    fn default() -> Settings {
        Settings {
            is_enabled: true,
            minimum_deal_percent: 20,
            compare_to: CompareTo::Value,
            minimum_price: 1000,
            budget: Budget::Robux(100_000),
            valued_only: true,
            skip_projected: true,
            skip_lowering: false,
            skip_unstable: false,
        }
    }
}

pub fn is_enabled(database: &SqlStorage) -> Result<bool, Box<dyn Error>> {
    let settings: Settings = load_settings(database, FEATURE)?;

    Ok(settings.is_enabled)
}

pub async fn read_budget(
    settings: &Settings,
    roblox_cookie: Option<&str>,
) -> Result<Option<i64>, Box<dyn Error>> {
    match settings.budget {
        Budget::Off => Ok(None),
        Budget::Robux(robux) => Ok(Some(robux)),
        Budget::Balance => {
            let cookie =
                roblox_cookie.ok_or("Your Roblox cookie isn't set up here. Enter a number")?;
            Ok(Some(roblox::fetch_robux_balance(cookie).await?))
        }
    }
}

#[cfg(test)]
#[path = "tests/deals_settings.rs"]
mod tests;
