//! The my ads page of the menu, where you save, post and time your ads.

use std::error::Error;
use serde_json::Value;
use worker::SqlStorage;
use super::FEATURE;
use super::my_ads_poster::{Account, Poster, can_post, read_now};
use super::my_ads_schedule::{
    COOLDOWN, MAX_POSTS_PER_DAY, PlannedPost, count_posts_per_day, count_posts_today,
    find_ready_time, plan_posts,
};
use super::my_ads_settings::{HOURS_PER_DAY, SavedAd, Settings, capitalize, list_names};
use crate::database::{load_settings, save_settings};
use crate::items::{OwnedItem, find_matches, list_owned_items};
use crate::menu::{
    Action, BLUE, GRAY, GREEN, MAX_OPTIONS, RED, SelectOption, build_button,
    build_form as build_menu_form, build_form_select, build_form_text, build_row, build_text,
    build_window, read_number,
};
use crate::offer::describe_values;
use crate::picture::{format_robux, shorten_with_decimals};
use crate::rolimons::ItemValues;

const RAP_INDEX: usize = 2;
const VALUE_INDEX: usize = 4;
const MAX_SLOTS: usize = 4;
const MAX_NAMED_MATCHES: usize = 3;
// Discord allows 40 parts in one message, and each ad takes 6.
const MAX_ADS: usize = 5;
const MAX_WAIT_MINUTES: i64 = 24 * 60;
const ALL_DAY: &str = "all day";
const TAGS: [&str; 10] = [
    "any",
    "demand",
    "rares",
    "robux",
    "upgrade",
    "downgrade",
    "rap",
    "wishlist",
    "projecteds",
    "adds",
];

fn add_numbers(item_ids: &[u64], values: &ItemValues, index: usize) -> i64 {
    item_ids
        .iter()
        .filter_map(|item_id| values.get(&item_id.to_string())?.get(index)?.as_i64())
        .sum()
}

fn describe_worth(ad: &SavedAd, values: &ItemValues) -> String {
    let give_value = add_numbers(&ad.give_ids, values, VALUE_INDEX) + ad.give_robux;
    let want_value = add_numbers(&ad.want_ids, values, VALUE_INDEX);
    if want_value == 0 || give_value == 0 {
        return shorten_with_decimals(give_value);
    }

    let gain_percent = (want_value - give_value) as f64 / give_value as f64 * 100.0;

    describe_values(give_value, want_value, gain_percent)
}

fn describe_ad(
    ad: &SavedAd,
    settings: &Settings,
    planned_posts: &[PlannedPost],
    is_postable: bool,
    values: &ItemValues,
) -> String {
    let mut give = list_names(&ad.give_ids, values);
    if ad.give_robux > 0 {
        give.push(format!("{} Robux", format_robux(ad.give_robux)));
    }

    let mut times = Vec::new();
    if !is_postable {
        times.push("⚠️ Item sold or on hold".to_string());
    }
    if let Some(planned_post) = planned_posts.iter().find(|post| post.ad_id == ad.id) {
        let icon = if settings.waiting_ids.contains(&ad.id) {
            "⏳"
        } else {
            "🔁"
        };
        times.push(format!("{icon} <t:{}:t>", planned_post.post_at));
    }
    if let Some(posted_at) = ad.posted_at {
        times.push(format!("✅ <t:{posted_at}:R>"));
    }
    let times_line = if times.is_empty() {
        String::new()
    } else {
        format!("\n-# {}", times.join(" · "))
    };

    format!(
        "**{}**\n{}\n-# {}{times_line}",
        ad.describe_want(values),
        describe_worth(ad, values),
        give.join(" + ")
    )
}

fn describe_hours(settings: &Settings) -> String {
    if (settings.start_hour, settings.end_hour) == (0, HOURS_PER_DAY) {
        return ALL_DAY.to_string();
    }

    format!("{}-{}", settings.start_hour, settings.end_hour)
}

fn describe_page(settings: &Settings, now: i64) -> String {
    let ready_at = find_ready_time(settings, now);
    let timer = if ready_at > now {
        format!("⏳ <t:{ready_at}:R>")
    } else {
        "🟢 Ready".to_string()
    };
    let problem = match &settings.problem {
        Some(problem) => format!("\n⚠️ {problem}"),
        None => String::new(),
    };

    format!(
        "## My ads\n{timer} · {}/{MAX_POSTS_PER_DAY}\n-# Auto every {} min, {}{problem}",
        count_posts_today(settings, now),
        settings.wait_minutes,
        describe_hours(settings)
    )
}

fn build_ad_buttons(ad: &SavedAd, is_waiting: bool) -> Value {
    let build_id = |action: &str| format!("{FEATURE}:{FEATURE}:{action}:{}", ad.id);
    let post_button = if is_waiting {
        build_button("Cancel", GRAY, &build_id("cancel"))
    } else {
        build_button("Post", BLUE, &build_id("post"))
    };
    let auto_button = if ad.is_auto {
        build_button("Auto on", GREEN, &build_id("auto"))
    } else {
        build_button("Auto off", GRAY, &build_id("auto"))
    };

    build_row(&[
        post_button,
        auto_button,
        build_button("Edit", GRAY, &build_id("ask_ad")),
        build_button("Delete", RED, &build_id("delete")),
    ])
}

fn fill_page(
    settings: &Settings,
    owned_items: &[OwnedItem],
    values: &ItemValues,
    now: i64,
) -> Vec<Value> {
    let planned_posts = plan_posts(settings, |ad| can_post(ad, owned_items), now);
    let mut page = vec![build_text(&describe_page(settings, now))];
    for ad in &settings.ads {
        let is_postable = can_post(ad, owned_items);
        let description = describe_ad(ad, settings, &planned_posts, is_postable, values);
        page.push(build_text(&description));
        page.push(build_ad_buttons(ad, settings.waiting_ids.contains(&ad.id)));
    }

    let mut buttons = vec![build_button("Timer", GRAY, "my_ads:my_ads:ask_timer")];
    if settings.ads.len() < MAX_ADS {
        buttons.insert(0, build_button("New ad", BLUE, "my_ads:my_ads:ask_ad"));
    }
    page.push(build_row(&buttons));

    page
}

pub fn summarize(database: &SqlStorage) -> Result<String, Box<dyn Error>> {
    let settings: Settings = load_settings(database, FEATURE)?;
    let automatic_count = settings.ads.iter().filter(|ad| ad.is_auto).count();

    Ok(format!(
        "{} saved, {automatic_count} auto",
        settings.ads.len()
    ))
}

pub fn build_page(
    database: &SqlStorage,
    values: &ItemValues,
) -> Result<Vec<Value>, Box<dyn Error>> {
    let settings: Settings = load_settings(database, FEATURE)?;
    let owned_items = list_owned_items(database)?;

    Ok(fill_page(&settings, &owned_items, values, read_now()))
}

fn build_ad_form(ad: &SavedAd, owned_items: &[OwnedItem], values: &ItemValues) -> Value {
    let give_options: Vec<SelectOption> = owned_items
        .iter()
        .take(MAX_OPTIONS)
        .map(|item| {
            let hold = if item.tradable_count == 0 { " ⏳" } else { "" };
            SelectOption {
                label: format!("{}{hold}", item.name),
                value: item.id.to_string(),
                is_chosen: ad.give_ids.contains(&item.id),
            }
        })
        .collect();
    let tag_options = TAGS.map(|tag| SelectOption {
        label: capitalize(tag),
        value: tag.to_string(),
        is_chosen: ad.want_tags.iter().any(|want_tag| want_tag == tag),
    });
    let give_robux = if ad.give_robux > 0 {
        ad.give_robux.to_string()
    } else {
        String::new()
    };
    let (id, title) = if ad.id == 0 {
        ("my_ads:my_ads:save".to_string(), "New ad")
    } else {
        (format!("my_ads:my_ads:save:{}", ad.id), "Edit ad")
    };

    build_window(
        &id,
        title,
        &[
            build_form_select("Give", "give", &give_options, 1, MAX_SLOTS),
            build_form_text("Give Robux", "give_robux", &give_robux, false),
            build_form_text(
                "Want, like PV, 8BRC",
                "want",
                &list_names(&ad.want_ids, values).join(", "),
                false,
            ),
            build_form_select("Want tags", "want_tags", &tag_options, 0, MAX_SLOTS),
        ],
    )
}

pub fn build_form(
    action: &Action,
    database: &SqlStorage,
    values: &ItemValues,
) -> Result<Value, Box<dyn Error>> {
    let mut settings: Settings = load_settings(database, FEATURE)?;
    if action.name == "ask_timer" {
        return Ok(build_menu_form(
            "my_ads:my_ads:timer",
            "Timer",
            &[
                ("Minutes between ads", settings.wait_minutes.to_string()),
                ("Hours, like 8-23, or all day", describe_hours(&settings)),
            ],
        ));
    }

    let owned_items = list_owned_items(database)?;
    if owned_items.is_empty() {
        return Err("You have no items to give".into());
    }
    let ad = if action.argument.is_empty() {
        SavedAd::default()
    } else {
        settings
            .find_ad(action.argument.parse()?)
            .ok_or("That ad is gone")?
            .clone()
    };

    Ok(build_ad_form(&ad, &owned_items, values))
}

fn find_wanted_id(name: &str, values: &ItemValues) -> Result<u64, Box<dyn Error>> {
    let matches = find_matches(values, name);

    match matches.as_slice() {
        [] => Err(format!("No item matches \"{name}\"").into()),
        [(item_id, _)] => Ok(*item_id),
        _ => {
            let names: Vec<&str> = matches
                .iter()
                .take(MAX_NAMED_MATCHES)
                .map(|(_, name)| name.as_str())
                .collect();
            Err(format!("\"{name}\" could be {}", names.join(", ")).into())
        }
    }
}

fn read_ad(fields: &[Vec<String>], values: &ItemValues) -> Result<SavedAd, Box<dyn Error>> {
    let [give, give_robux, want, want_tags] = fields else {
        return Err("Unknown form".into());
    };
    let give_ids = give
        .iter()
        .map(|item_id| item_id.parse())
        .collect::<Result<Vec<u64>, _>>()?;
    let robux_text = give_robux.first().map_or("", |text| text.trim());
    let give_robux = if robux_text.is_empty() {
        0
    } else {
        read_number(robux_text).ok_or("Enter Robux as a number")?
    };
    let want_ids = want
        .iter()
        .flat_map(|text| text.split(','))
        .map(str::trim)
        .filter(|name| !name.is_empty())
        .map(|name| find_wanted_id(name, values))
        .collect::<Result<Vec<u64>, _>>()?;

    let wanted_count = want_ids.len() + want_tags.len();
    if give_ids.is_empty() || give_ids.len() > MAX_SLOTS {
        return Err(format!("Give 1 to {MAX_SLOTS} items").into());
    }
    if wanted_count == 0 || wanted_count > MAX_SLOTS {
        return Err(format!("Want 1 to {MAX_SLOTS} items and tags together").into());
    }
    // Rolimon's refuses more Robux than half of your items' RAP.
    let max_robux = add_numbers(&give_ids, values, RAP_INDEX) / 2;
    if !(0..=max_robux).contains(&give_robux) {
        let max_robux = format_robux(max_robux);
        return Err(format!("Give up to {max_robux} Robux with these items").into());
    }

    Ok(SavedAd {
        give_ids,
        give_robux,
        want_ids,
        want_tags: want_tags.clone(),
        ..SavedAd::default()
    })
}

fn save_ad(
    settings: &mut Settings,
    action: &Action,
    values: &ItemValues,
) -> Result<(), Box<dyn Error>> {
    let new_ad = read_ad(&action.fields, values)?;
    if action.argument.is_empty() {
        if settings.ads.len() >= MAX_ADS {
            return Err(format!("You can save up to {MAX_ADS} ads").into());
        }

        settings.newest_id += 1;
        settings.ads.push(SavedAd {
            id: settings.newest_id,
            ..new_ad
        });
        return Ok(());
    }

    let ad = settings
        .find_ad(action.argument.parse()?)
        .ok_or("That ad is gone")?;
    *ad = SavedAd {
        id: ad.id,
        is_auto: ad.is_auto,
        posted_at: ad.posted_at,
        ..new_ad
    };

    Ok(())
}

fn read_hours(text: &str) -> Option<(i64, i64)> {
    if text.trim().eq_ignore_ascii_case(ALL_DAY) {
        return Some((0, HOURS_PER_DAY));
    }

    let (start_hour, end_hour) = text.split_once('-')?;
    let start_hour = start_hour.trim().parse().ok()?;
    let end_hour = end_hour.trim().parse().ok()?;

    (0 <= start_hour && start_hour < end_hour && end_hour <= HOURS_PER_DAY)
        .then_some((start_hour, end_hour))
}

fn save_timer(settings: &mut Settings, fields: &[String]) -> Result<(), Box<dyn Error>> {
    let [minutes, hours] = fields else {
        return Err("Unknown form".into());
    };
    let min_wait_minutes = COOLDOWN.as_secs() as i64 / 60;
    let wait_minutes = read_number(minutes)
        .filter(|minutes| (min_wait_minutes..=MAX_WAIT_MINUTES).contains(minutes))
        .ok_or_else(|| format!("Enter {min_wait_minutes} minutes or more"))?;
    let (start_hour, end_hour) = read_hours(hours).ok_or("Enter hours like 8-23, or all day")?;
    let posts_per_day = count_posts_per_day(wait_minutes, start_hour, end_hour);
    if posts_per_day > MAX_POSTS_PER_DAY as i64 {
        return Err(format!(
            "That's {posts_per_day} ads a day. Rolimon's allows {MAX_POSTS_PER_DAY}"
        )
        .into());
    }

    settings.wait_minutes = wait_minutes;
    settings.start_hour = start_hour;
    settings.end_hour = end_hour;

    Ok(())
}

fn change_settings(
    settings: &mut Settings,
    action: &Action,
    owned_items: &[OwnedItem],
    values: &ItemValues,
) -> Result<(), Box<dyn Error>> {
    match action.name.as_str() {
        "save" => return save_ad(settings, action, values),
        "timer" => return save_timer(settings, &action.values),
        _ => {}
    }

    let ad_id = action.argument.parse()?;
    let ad = settings.find_ad(ad_id).ok_or("That ad is gone")?;
    match action.name.as_str() {
        "auto" => ad.is_auto = !ad.is_auto,
        "post" => {
            if !can_post(ad, owned_items) {
                return Err("You sold an item in this ad, or it's on hold".into());
            }
            settings.wait_for_post(ad_id);
            settings.try_again_at = 0;
        }
        "cancel" => settings.stop_waiting(ad_id),
        "delete" => settings.delete_ad(ad_id),
        _ => return Err("Unknown button".into()),
    }

    Ok(())
}

pub async fn run_action(
    action: &Action,
    database: &SqlStorage,
    values: &ItemValues,
    account: &Account,
) -> Result<(), Box<dyn Error>> {
    let mut settings: Settings = load_settings(database, FEATURE)?;
    let owned_items = list_owned_items(database)?;
    change_settings(&mut settings, action, &owned_items, values)?;
    settings.problem = None;
    save_settings(database, FEATURE, &settings)?;

    if action.name == "post" {
        Poster::new(database, account).post_next(values).await?;
    }

    Ok(())
}

#[cfg(test)]
#[path = "tests/my_ads_menu.rs"]
mod tests;
