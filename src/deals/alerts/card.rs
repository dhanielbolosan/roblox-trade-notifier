//! Draws the picture shown inside a deal alert.
//!
//! The design is in `assets/deal-card.svg`, with blanks like `{price}`.
//! This file fills in the blanks and turns the result into a PNG picture.

use std::collections::HashMap;
use std::error::Error;
use crate::deals::deals_settings::CompareTo;
use crate::deals::tracking::rules::Item;
use crate::picture::{draw_picture, escape_xml, format_robux, shorten_number, warning_badge};

const TEMPLATE: &str = include_str!("../../../assets/deal-card.svg");
const BADGE_PLACEMENT: &str = r#"<svg x="10" y="128" width="32" height="32" "#;

const MAX_NAME_LINE_LENGTH: usize = 36;
const NAME_LINE_HEIGHT: usize = 24;
const BODY_TOP: usize = 46;
const BODY_HEIGHT: usize = 212;

pub struct DealCard<'item> {
    pub item: &'item Item,
    pub price: i64,
    pub rap: i64,
    pub deal_percent: i64,
    pub compared_to: CompareTo,
    pub has_budget: bool,
}

fn split_name(name: &str) -> (&str, &str) {
    if name.chars().count() <= MAX_NAME_LINE_LENGTH {
        return (name, "");
    }

    let split_position = name
        .char_indices()
        .take(MAX_NAME_LINE_LENGTH + 1)
        .filter(|(_, letter)| *letter == ' ')
        .last()
        .map_or(name.len(), |(position, _)| position);

    (&name[..split_position], name[split_position..].trim_start())
}

fn fill_template(card: &DealCard) -> String {
    let item = card.item;
    let (first_name_line, second_name_line) = split_name(&item.name);
    let extra_height = if second_name_line.is_empty() {
        0
    } else {
        NAME_LINE_HEIGHT
    };
    let body_top = BODY_TOP + extra_height;
    let value = item.value.map_or("None".to_string(), shorten_number);
    let footer = if card.has_budget {
        "In your budget"
    } else {
        ""
    };
    let compared_to = match card.compared_to {
        CompareTo::Value => "value",
        CompareTo::Rap => "RAP",
    };

    TEMPLATE
        .replace(
            "{warning}",
            &warning_badge(item.is_projected, item.trend, BADGE_PLACEMENT),
        )
        .replace("{card_height}", &(body_top + BODY_HEIGHT).to_string())
        .replace("{body_top}", &body_top.to_string())
        .replace("{price}", &format_robux(card.price))
        .replace("{rap}", &shorten_number(card.rap))
        .replace("{value}", &value)
        .replace("{footer}", footer)
        .replace(
            "{deal}",
            &format!("{}% under {compared_to}", card.deal_percent),
        )
        .replace("{first_name_line}", &escape_xml(first_name_line))
        .replace("{second_name_line}", &escape_xml(second_name_line))
}

pub fn draw_deal_card(card: &DealCard, thumbnail: Vec<u8>) -> Result<Vec<u8>, Box<dyn Error>> {
    let images = HashMap::from([("thumbnail".to_string(), thumbnail)]);

    draw_picture(&fill_template(card), images)
}

#[cfg(test)]
#[path = "../tests/card.rs"]
mod tests;
