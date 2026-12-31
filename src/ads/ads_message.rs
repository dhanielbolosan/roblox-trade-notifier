//! Writes the phone notification and the Discord message of a trade ad.

use serde_json::{Value, json};
use super::ads_feed::TradeAd;
use super::ads_filter::Deal;
use crate::discord::{PICTURE_URL, build_buttons};
use crate::offer::{Offer, describe_values, find_gain};

pub const AD_LABEL: &str = "Trade ad";
pub const AD_COLOR: u32 = 0x0f6cbd;

fn list_names(offer: &Offer) -> Vec<&str> {
    offer.items.iter().map(|item| item.name.trim()).collect()
}

fn describe_request(deal: &Deal) -> String {
    let names: Vec<String> = deal
        .give
        .items
        .iter()
        .map(|item| match &item.replaces {
            Some(replaced) => format!("~~{}~~ {}", replaced.name.trim(), item.name.trim()),
            None => item.name.trim().to_string(),
        })
        .collect();

    names.join(" + ")
}

fn describe_deal(deal: &Deal) -> String {
    describe_values(
        deal.give.total_value(),
        deal.get.total_value(),
        find_gain(&deal.give, &deal.get).percent,
    )
}

pub fn build_player_ads_url(player_id: u64) -> String {
    format!("https://www.rolimons.com/playertrades/{player_id}")
}

pub fn build_phone_title(deal: &Deal) -> String {
    format!("{AD_LABEL} {}", list_names(&deal.give).join(" + "))
}

pub fn build_phone_text(deal: &Deal) -> String {
    format!(
        "{}\n{}",
        describe_deal(deal),
        list_names(&deal.get).join(", ")
    )
}

pub fn build_message(ad: &TradeAd, deal: &Deal) -> Value {
    let username = ad.username.replace('_', "\\_");
    let others = if deal.other_names.is_empty() {
        String::new()
    } else {
        format!("\n-# or {}", deal.other_names.join(", "))
    };
    let description = format!(
        "@{username} wants {}{others}\n-# <t:{}:R>",
        describe_request(deal),
        ad.posted_at
    );
    let trade_url = format!("https://www.roblox.com/users/{}/trade", ad.player_id);
    let links = [
        ("Send trade", trade_url),
        ("View ads", build_player_ads_url(ad.player_id)),
    ];

    // Nobody is mentioned, because a player could be named "everyone".
    json!({
        "content": format!("{AD_LABEL} {}", describe_deal(deal)),
        "allowed_mentions": { "parse": [] },
        "embeds": [{
            "color": AD_COLOR,
            "description": description,
            "image": { "url": PICTURE_URL },
        }],
        "components": [build_buttons(&links)],
    })
}
