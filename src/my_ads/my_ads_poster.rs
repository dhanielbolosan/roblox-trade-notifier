//! Posts one ad on Rolimon's when its time comes, and handles refusals.
//!
//! It uses your Rolimon's login, which is only sent to rolimons.com.

use std::collections::HashMap;
use std::error::Error;
use std::time::Duration;
use serde::Deserialize;
use serde_json::{Value, json};
use worker::{Date, Method, SqlStorage, console_log};
use super::FEATURE;
use super::my_ads_schedule::{forget_old_posts, plan_posts};
use super::my_ads_settings::{SavedAd, Settings};
use crate::bark::{Bark, Notification};
use crate::database::{load_settings, save_settings};
use crate::items::{OwnedItem, list_owned_items, read_name};
use crate::rolimons::ItemValues;
use crate::web;

const CREATE_AD_URL: &str = "https://api.rolimons.com/tradeads/v2/createad";
const ITEM_TYPES_URL: &str = "https://api.rolimons.com/items/v3/itemdetails";
const MY_ADS_URL: &str = "https://www.rolimons.com/playertrades";
const ITEM_TYPE: u8 = 1;
const BUNDLE_TYPE: u8 = 2;
const NAME_INDEX: usize = 0;
const COOLDOWN_RETRY: Duration = Duration::from_secs(60);
const FAILURE_RETRY: Duration = Duration::from_secs(15 * 60);

pub struct Account {
    pub user_id: u64,
    pub rolimons_cookie: Option<String>,
}

pub struct Poster<'database> {
    database: &'database SqlStorage,
    account: &'database Account,
}

#[derive(Deserialize)]
struct ItemTypes {
    assets: HashMap<String, Vec<Value>>,
    bundles: HashMap<String, Vec<Value>>,
}

#[derive(Default, Deserialize)]
#[serde(default)]
struct PostAnswer {
    success: bool,
    code: i64,
}

#[derive(Debug, PartialEq)]
enum Refusal {
    TooSoon,
    TryLater(String),
    BadAd(String),
    BadAccount(String),
}

pub fn read_now() -> i64 {
    (Date::now().as_millis() / 1000) as i64
}

pub fn can_post(ad: &SavedAd, owned_items: &[OwnedItem]) -> bool {
    ad.give_ids.iter().all(|give_id| {
        owned_items
            .iter()
            .any(|item| item.id == *give_id && item.tradable_count > 0)
    })
}

// Rolimon's lists limited faces as bundles, with a different ID.
fn build_item(item_id: u64, types: &ItemTypes, values: &ItemValues) -> Result<Value, Refusal> {
    if types.assets.contains_key(&item_id.to_string()) {
        return Ok(json!({ "item_id": item_id, "item_type": ITEM_TYPE }));
    }

    let name = read_name(values, item_id).unwrap_or_default();
    let bundle_id = types
        .bundles
        .iter()
        .find(|(_, bundle)| bundle.get(NAME_INDEX).and_then(Value::as_str) == Some(name))
        .and_then(|(bundle_id, _)| bundle_id.parse::<u64>().ok())
        .ok_or_else(|| Refusal::BadAd(format!("Rolimon's doesn't list {name}")))?;

    Ok(json!({ "item_id": bundle_id, "item_type": BUNDLE_TYPE }))
}

fn build_ad(
    ad: &SavedAd,
    user_id: u64,
    types: &ItemTypes,
    values: &ItemValues,
) -> Result<Value, Refusal> {
    let build_items = |item_ids: &[u64]| -> Result<Vec<Value>, Refusal> {
        item_ids
            .iter()
            .map(|item_id| build_item(*item_id, types, values))
            .collect()
    };
    let mut offer = json!({ "items": build_items(&ad.give_ids)? });
    if ad.give_robux > 0 {
        offer["robux"] = json!(ad.give_robux);
    }

    Ok(json!({
        "player_id": user_id,
        "offer": offer,
        "request": { "items": build_items(&ad.want_ids)?, "tags": ad.want_tags },
    }))
}

fn read_refusal(status: u16, code: i64) -> Refusal {
    match code {
        7105 => Refusal::TooSoon,
        4 | 5 => Refusal::BadAccount("Rolimon's login expired".to_string()),
        7101 => Refusal::BadAccount("Roblox account is terminated".to_string()),
        7102 => Refusal::BadAccount("Rolimon's turned off your trade ads".to_string()),
        7108 => Refusal::BadAccount("Trade ads need Premium".to_string()),
        2 | 7100 => Refusal::BadAd("Rolimon's says this ad is invalid".to_string()),
        7104 => Refusal::BadAd("Rolimon's doesn't see an item in your inventory".to_string()),
        7109 => Refusal::BadAd("Your Rolimon's wishlist is empty".to_string()),
        7110 => Refusal::BadAd("Too much Robux offered".to_string()),
        7111 => Refusal::BadAd("You can ask for up to 5 times what you give".to_string()),
        14 => Refusal::TryLater("Rolimon's daily limit reached".to_string()),
        7106 | 7107 => {
            Refusal::TryLater("Open your Rolimon's profile to rescan your items".to_string())
        }
        0 => Refusal::TryLater(format!("Rolimon's answered {status}")),
        _ => Refusal::TryLater(format!("Rolimon's answered {status}, code {code}")),
    }
}

fn record_result(settings: &mut Settings, ad_id: u64, result: Result<(), Refusal>, now: i64) {
    let retry_at = |wait: Duration| now + wait.as_secs() as i64;

    match result {
        Ok(()) => {
            forget_old_posts(settings, now);
            settings.post_times.push(now);
            settings.stop_waiting(ad_id);
            settings.problem = None;
            if let Some(ad) = settings.find_ad(ad_id) {
                ad.posted_at = Some(now);
            }
        }
        Err(Refusal::TooSoon) => settings.try_again_at = retry_at(COOLDOWN_RETRY),
        Err(Refusal::TryLater(problem)) => {
            settings.try_again_at = retry_at(FAILURE_RETRY);
            settings.problem = Some(problem);
        }
        Err(Refusal::BadAd(problem)) => {
            settings.stop_waiting(ad_id);
            settings.problem = Some(problem);
            if let Some(ad) = settings.find_ad(ad_id) {
                ad.is_auto = false;
            }
        }
        Err(Refusal::BadAccount(problem)) => {
            settings.waiting_ids.clear();
            settings.problem = Some(problem);
            for ad in &mut settings.ads {
                ad.is_auto = false;
            }
        }
    }
}

impl Poster<'_> {
    pub fn new<'database>(
        database: &'database SqlStorage,
        account: &'database Account,
    ) -> Poster<'database> {
        Poster { database, account }
    }

    async fn post(&self, ad: &SavedAd, values: &ItemValues) -> Result<(), Refusal> {
        let cookie = self
            .account
            .rolimons_cookie
            .as_ref()
            .ok_or_else(|| Refusal::BadAccount("Rolimon's login is missing".to_string()))?;
        let try_later = |error: Box<dyn Error>| Refusal::TryLater(error.to_string());

        let types: ItemTypes = web::fetch_json(ITEM_TYPES_URL, &[])
            .await
            .map_err(try_later)?;
        let message = build_ad(ad, self.account.user_id, &types, values)?;
        let login = format!("_RoliVerification={cookie}");
        let headers = [("Cookie", login.as_str())];
        let mut response = web::send_json(Method::Post, CREATE_AD_URL, &headers, &message)
            .await
            .map_err(try_later)?;

        let text = response.text().await.unwrap_or_default();
        let answer: PostAnswer = serde_json::from_str(&text).unwrap_or_default();
        if answer.success {
            return Ok(());
        }

        Err(read_refusal(response.status_code(), answer.code))
    }

    pub async fn post_next(&self, values: &ItemValues) -> Result<(), Box<dyn Error>> {
        let settings: Settings = load_settings(self.database, FEATURE)?;
        let owned_items = list_owned_items(self.database)?;
        let now = read_now();
        let planned_posts = plan_posts(&settings, |ad| can_post(ad, &owned_items), now);
        let next_ad = planned_posts
            .first()
            .filter(|planned_post| planned_post.post_at <= now)
            .and_then(|planned_post| settings.ads.iter().find(|ad| ad.id == planned_post.ad_id));
        let Some(ad) = next_ad else {
            return Ok(());
        };

        let result = self.post(ad, values).await;
        console_log!("Trade ad post: {result:?}");

        // You may have changed your ads while Rolimon's was answering.
        let mut settings: Settings = load_settings(self.database, FEATURE)?;
        record_result(&mut settings, ad.id, result, read_now());

        save_settings(self.database, FEATURE, &settings)
    }

    pub async fn check(&self, values: &ItemValues, bark: &Bark) -> Result<(), Box<dyn Error>> {
        let old_settings: Settings = load_settings(self.database, FEATURE)?;
        self.post_next(values).await?;

        let settings: Settings = load_settings(self.database, FEATURE)?;
        if let Some(problem) = &settings.problem
            && old_settings.problem != settings.problem
        {
            bark.send(&Notification {
                title: "Trade ad not posted",
                text: problem,
                link: &format!("{MY_ADS_URL}/{}", self.account.user_id),
            })
            .await?;
        }

        Ok(())
    }
}

#[cfg(test)]
#[path = "tests/my_ads_poster.rs"]
mod tests;
