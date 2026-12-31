//! Your saved ads and when they get posted, kept in the database.

use serde::{Deserialize, Serialize};
use crate::items::read_short_name;
use crate::rolimons::ItemValues;

const DEFAULT_WAIT_MINUTES: i64 = 25;
pub const HOURS_PER_DAY: i64 = 24;

#[derive(Clone, Default, Serialize, Deserialize)]
pub struct SavedAd {
    pub id: u64,
    pub give_ids: Vec<u64>,
    pub give_robux: i64,
    pub want_ids: Vec<u64>,
    pub want_tags: Vec<String>,
    pub is_auto: bool,
    pub posted_at: Option<i64>,
}

#[derive(Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub ads: Vec<SavedAd>,
    pub newest_id: u64,
    pub wait_minutes: i64,
    pub start_hour: i64,
    pub end_hour: i64,
    pub waiting_ids: Vec<u64>,
    pub post_times: Vec<i64>,
    pub try_again_at: i64,
    pub problem: Option<String>,
}

impl Default for Settings {
    fn default() -> Settings {
        Settings {
            ads: Vec::new(),
            newest_id: 0,
            wait_minutes: DEFAULT_WAIT_MINUTES,
            start_hour: 0,
            end_hour: HOURS_PER_DAY,
            waiting_ids: Vec::new(),
            post_times: Vec::new(),
            try_again_at: 0,
            problem: None,
        }
    }
}

pub fn list_names(item_ids: &[u64], values: &ItemValues) -> Vec<String> {
    item_ids
        .iter()
        .map(|item_id| read_short_name(values, *item_id).unwrap_or("?").to_string())
        .collect()
}

pub fn capitalize(tag: &str) -> String {
    let (first_letter, rest) = tag.split_at(1);

    format!("{}{rest}", first_letter.to_uppercase())
}

impl SavedAd {
    pub fn describe_want(&self, values: &ItemValues) -> String {
        let mut names = list_names(&self.want_ids, values);
        names.extend(self.want_tags.iter().map(|tag| capitalize(tag)));

        names.join(" + ")
    }
}

impl Settings {
    pub fn find_ad(&mut self, ad_id: u64) -> Option<&mut SavedAd> {
        self.ads.iter_mut().find(|ad| ad.id == ad_id)
    }

    pub fn delete_ad(&mut self, ad_id: u64) {
        self.ads.retain(|ad| ad.id != ad_id);
        self.stop_waiting(ad_id);
    }

    pub fn wait_for_post(&mut self, ad_id: u64) {
        if !self.waiting_ids.contains(&ad_id) {
            self.waiting_ids.push(ad_id);
        }
    }

    pub fn stop_waiting(&mut self, ad_id: u64) {
        self.waiting_ids.retain(|waiting_id| *waiting_id != ad_id);
    }
}
