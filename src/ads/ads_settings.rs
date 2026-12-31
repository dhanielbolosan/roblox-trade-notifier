//! What you want for each item, saved in the database: the least profit when
//! you trade it down, and whether you want to trade it up.
//!
//! An item you just got is in neither list, so its alerts are off.

use std::collections::{BTreeMap, BTreeSet};
use std::error::Error;
use serde::{Deserialize, Serialize};
use worker::SqlStorage;
use super::FEATURE;
use crate::database::load_settings;

const BUNNY_EARS: u64 = 1080949;
const BLARING_BLUE_ELECTRIC_GUITAR: u64 = 15121267846;
const PINSTRIPE_FEDORA: u64 = 14463095;
const DESERT_SCOUT: u64 = 77359855;
const NEON_GREEN_BEAUTIFUL_HAIR: u64 = 151786902;

#[derive(Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub is_enabled: bool,
    pub max_win_percent: Option<i64>,
    pub minimum_profits: BTreeMap<u64, i64>,
    pub upgrade_ids: BTreeSet<u64>,
}

impl Default for Settings {
    fn default() -> Settings {
        Settings {
            is_enabled: true,
            max_win_percent: Some(20),
            minimum_profits: BTreeMap::from([
                (BUNNY_EARS, 3000),
                (BLARING_BLUE_ELECTRIC_GUITAR, 2000),
                (PINSTRIPE_FEDORA, 1000),
                (DESERT_SCOUT, -1000),
            ]),
            upgrade_ids: BTreeSet::from([
                BUNNY_EARS,
                BLARING_BLUE_ELECTRIC_GUITAR,
                PINSTRIPE_FEDORA,
                DESERT_SCOUT,
                NEON_GREEN_BEAUTIFUL_HAIR,
            ]),
        }
    }
}

impl Settings {
    pub fn is_on(&self, item_id: u64) -> bool {
        self.minimum_profits.contains_key(&item_id) || self.upgrade_ids.contains(&item_id)
    }

    pub fn keep_only(&mut self, is_owned: impl Fn(u64) -> bool) {
        self.minimum_profits.retain(|item_id, _| is_owned(*item_id));
        self.upgrade_ids.retain(|item_id| is_owned(*item_id));
    }
}

pub fn is_enabled(database: &SqlStorage) -> Result<bool, Box<dyn Error>> {
    let settings: Settings = load_settings(database, FEATURE)?;

    Ok(settings.is_enabled)
}
