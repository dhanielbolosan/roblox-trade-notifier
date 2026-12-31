//! Draws the picture of a trade, for trade alerts and trade ads.
//!
//! The designs are in `assets/`: `trade-card.svg` is the whole card,
//! `trade-row.svg` is one side of the trade, `trade-item.svg` is one item, and
//! `trade-swap.svg` is the small picture of the item that one replaces.

use std::collections::{BTreeSet, HashMap};
use std::error::Error;
use crate::offer::{Gain, Offer, OfferItem, find_gain, robux_after_tax};
use crate::picture::{
    draw_picture, escape_xml, format_robux, shorten_number, shorten_with_decimals, warning_badge,
};
use crate::roblox;

const CARD_TEMPLATE: &str = include_str!("../assets/trade-card.svg");
const ROW_TEMPLATE: &str = include_str!("../assets/trade-row.svg");
const ITEM_TEMPLATE: &str = include_str!("../assets/trade-item.svg");
const SWAP_TEMPLATE: &str = include_str!("../assets/trade-swap.svg");
const BADGE_PLACEMENT: &str = r#"<svg x="4" y="60" width="22" height="22" "#;
const GAIN_COLOR: &str = "#23a55a";
const LOSS_COLOR: &str = "#f4666a";
const ITEM_SPACING: f64 = 95.5;
const MAX_NAME_LINE_LENGTH: usize = 14;

const HEADSHOT: &str = "headshot";
const FIRST_ROW_TOP: usize = 50;
const SECOND_ROW_TOP: usize = 225;

pub struct TradeCard<'trade> {
    pub label: &'trade str,
    pub label_color: u32,
    pub username: &'trade str,
    pub give: &'trade Offer,
    pub get: &'trade Offer,
    pub is_get_first: bool,
}

fn image_name(item_id: u64, is_bundle: bool) -> String {
    format!("{is_bundle}-{item_id}")
}

fn describe_gain(gain: &Gain) -> String {
    let sign = if gain.robux < 0 { "-" } else { "+" };

    format!(
        "{sign}{} ({sign}{:.1}%)",
        shorten_with_decimals(gain.robux.abs()),
        gain.percent.abs()
    )
}

fn shorten_line(line: &str) -> String {
    if line.chars().count() <= MAX_NAME_LINE_LENGTH {
        return line.to_string();
    }

    let start: String = line.chars().take(MAX_NAME_LINE_LENGTH - 1).collect();
    format!("{}…", start.trim_end())
}

fn split_name(name: &str) -> (String, String) {
    let mut first_line = String::new();
    let mut words = name.split_whitespace().peekable();

    while let Some(word) = words.peek() {
        let length = first_line.chars().count() + word.chars().count() + 1;
        if !first_line.is_empty() && length > MAX_NAME_LINE_LENGTH {
            break;
        }
        if !first_line.is_empty() {
            first_line.push(' ');
        }
        first_line.push_str(word);
        words.next();
    }
    let second_line = words.collect::<Vec<&str>>().join(" ");

    (shorten_line(&first_line), shorten_line(&second_line))
}

fn fill_item(position: usize, item: &OfferItem) -> String {
    let (first_name_line, second_name_line) = split_name(&item.name);
    let left = position as f64 * ITEM_SPACING;
    let swap = match &item.replaces {
        Some(replaced) => SWAP_TEMPLATE.replace("{image}", &image_name(replaced.id, false)),
        None => String::new(),
    };

    ITEM_TEMPLATE
        .replace("{left}", &left.to_string())
        .replace("{image}", &image_name(item.id, item.is_bundle))
        .replace("{swap}", &swap)
        .replace(
            "{warning}",
            &warning_badge(item.is_projected, item.trend, BADGE_PLACEMENT),
        )
        .replace("{rap}", &shorten_number(item.rap))
        .replace("{value}", &shorten_number(item.value))
        .replace("{first_name_line}", &escape_xml(&first_name_line))
        .replace("{second_name_line}", &escape_xml(&second_name_line))
}

fn fill_row(top: usize, label: &str, offer: &Offer, is_taxed: bool) -> String {
    let items: String = offer
        .items
        .iter()
        .enumerate()
        .map(|(position, item)| fill_item(position, item))
        .collect();
    let robux = if offer.robux > 0 {
        format!("+ R$ {}", format_robux(offer.robux))
    } else {
        String::new()
    };
    let after_tax = if is_taxed && offer.robux > 0 {
        format!("{} a/t", format_robux(robux_after_tax(offer.robux)))
    } else {
        String::new()
    };

    ROW_TEMPLATE
        .replace("{top}", &top.to_string())
        .replace("{label}", label)
        .replace("{robux}", &robux)
        .replace("{after_tax}", &after_tax)
        .replace("{total_rap}", &shorten_number(offer.total_rap()))
        .replace("{total_value}", &shorten_number(offer.total_value()))
        .replace("{items}", &items)
}

pub async fn fetch_images(
    partner_id: u64,
    offers: [&Offer; 2],
) -> Result<HashMap<String, Vec<u8>>, Box<dyn Error>> {
    let mut images = HashMap::new();
    images.insert(
        HEADSHOT.to_string(),
        roblox::fetch_headshot(partner_id).await.unwrap_or_default(),
    );

    for is_bundle in [false, true] {
        let items = offers
            .iter()
            .flat_map(|offer| &offer.items)
            .filter(|item| item.is_bundle == is_bundle);
        let item_ids: BTreeSet<u64> = items
            .flat_map(|item| {
                [
                    Some(item.id),
                    item.replaces.as_ref().map(|replaced| replaced.id),
                ]
            })
            .flatten()
            .collect();
        let item_ids: Vec<u64> = item_ids.into_iter().collect();

        let mut thumbnails = roblox::fetch_small_thumbnails(&item_ids, is_bundle)
            .await
            .unwrap_or_default();
        for item_id in item_ids {
            let name = image_name(item_id, is_bundle);
            images.insert(name, thumbnails.remove(&item_id).unwrap_or_default());
        }
    }

    Ok(images)
}

pub fn draw_trade_card(
    card: &TradeCard,
    images: HashMap<String, Vec<u8>>,
) -> Result<Vec<u8>, Box<dyn Error>> {
    let gain = find_gain(card.give, card.get);
    let gain_color = if gain.robux < 0 {
        LOSS_COLOR
    } else {
        GAIN_COLOR
    };

    let (give_top, get_top) = if card.is_get_first {
        (SECOND_ROW_TOP, FIRST_ROW_TOP)
    } else {
        (FIRST_ROW_TOP, SECOND_ROW_TOP)
    };

    let design = CARD_TEMPLATE
        .replace("{label}", card.label)
        .replace("{label_color}", &format!("#{:06x}", card.label_color))
        .replace("{gain}", &describe_gain(&gain))
        .replace("{gain_color}", gain_color)
        .replace("{give}", &fill_row(give_top, "You give", card.give, false))
        .replace("{get}", &fill_row(get_top, "You get", card.get, true))
        .replace("{username}", &escape_xml(card.username));

    draw_picture(&design, images)
}

#[cfg(test)]
#[path = "tests/trade_card.rs"]
mod tests;
