//! Which parts of the extension are turned off, saved in the database.

use std::error::Error;
use serde::{Deserialize, Serialize};
use worker::SqlStorage;
use super::FEATURE;
use crate::database::load_settings;

// The extension looks these names up, so change them in both places.
pub const PARTS: [(&str, &str); 11] = [
    ("trade_values", "Values on trades"),
    ("trade_list_values", "Values on trade lists"),
    ("catalog_values", "Values on the catalog"),
    ("profile_values", "Values on profiles"),
    ("win_loss", "Win/loss"),
    ("win_loss_rap", "RAP in win/loss"),
    ("after_tax", "Robux after tax"),
    ("rare_flags", "Rare flags"),
    ("projected_flags", "Projected flags"),
    ("item_links", "Item links"),
    ("player_links", "Player links"),
];

#[derive(Default, PartialEq, Debug, Serialize, Deserialize)]
pub struct Settings {
    pub hidden_parts: Vec<String>,
}

impl Settings {
    pub fn is_shown(&self, part: &str) -> bool {
        !self
            .hidden_parts
            .iter()
            .any(|hidden_part| hidden_part == part)
    }

    pub fn switch(&mut self, part: &str, is_shown: bool) {
        self.hidden_parts.retain(|hidden_part| hidden_part != part);
        if !is_shown {
            self.hidden_parts.push(part.to_string());
        }
    }
}

pub fn load_hidden_parts(database: &SqlStorage) -> Result<Vec<String>, Box<dyn Error>> {
    let settings: Settings = load_settings(database, FEATURE)?;

    Ok(settings.hidden_parts)
}
