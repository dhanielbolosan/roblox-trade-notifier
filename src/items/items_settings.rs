//! Which item alerts you want, saved in the database.

use std::collections::BTreeMap;
use std::error::Error;
use serde::{Deserialize, Serialize};
use worker::SqlStorage;
use super::FEATURE;
use super::items_snapshot::Snapshot;
use crate::database::load_settings;

// Settings saved before an option existed get its default.
#[derive(Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub is_enabled: bool,
    pub muted_ids: Vec<u64>,
    pub tracked_items: BTreeMap<u64, String>,
}

impl Default for Settings {
    fn default() -> Settings {
        Settings {
            is_enabled: true,
            muted_ids: Vec::new(),
            tracked_items: BTreeMap::new(),
        }
    }
}

impl Settings {
    pub fn is_muted(&self, item_id: u64) -> bool {
        self.muted_ids.contains(&item_id)
    }

    pub fn allows(&self, item_id: u64) -> bool {
        self.is_enabled && !self.is_muted(item_id)
    }

    pub fn forget_old_mutes(&mut self, snapshot: &Snapshot) {
        let tracked_items = &self.tracked_items;
        self.muted_ids.retain(|item_id| {
            tracked_items.contains_key(item_id)
                || snapshot.known_copies().any(|copy| copy.item_id == *item_id)
        });
    }

    pub fn switch_item(&mut self, item_id: u64, is_on: bool) {
        self.muted_ids.retain(|muted_id| *muted_id != item_id);
        if !is_on {
            self.muted_ids.push(item_id);
        }
    }
}

pub fn is_enabled(database: &SqlStorage) -> Result<bool, Box<dyn Error>> {
    let settings: Settings = load_settings(database, FEATURE)?;

    Ok(settings.is_enabled)
}
