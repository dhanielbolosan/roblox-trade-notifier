//! Draws the picture shown inside a deal alert.
//!
//! The design is in `assets/deal-card.svg`, with blanks like `{price}`.
//! This file fills in the blanks and turns the result into a PNG picture.

use std::error::Error;
use std::sync::Arc;
use resvg::tiny_skia::{Pixmap, Transform};
use resvg::usvg::fontdb::Database;
use resvg::usvg::{FontdbResolver, ImageHrefResolver, ImageKind, Options, Resolvers, Tree};
use crate::deals::deals_settings::CompareTo;
use crate::deals::tracking::rules::{Item, Trend};

const TEMPLATE: &str = include_str!("../../../assets/deal-card.svg");
const REGULAR_FONT: &[u8] = include_bytes!("../../../assets/NotoSans-Regular.ttf");
const BOLD_FONT: &[u8] = include_bytes!("../../../assets/NotoSans-Bold.ttf");
const PROJECTED_BADGE: &str = include_str!("../../../assets/badges/projected.svg");
const LOWERING_BADGE: &str = include_str!("../../../assets/badges/lowering.svg");
const UNSTABLE_BADGE: &str = include_str!("../../../assets/badges/unstable.svg");
const BADGE_PLACEMENT: &str = r#"<svg x="10" y="128" width="32" height="32" "#;

const IMAGE_SCALE: f32 = 2.0;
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

fn load_fonts() -> Database {
    let mut fonts = Database::new();
    fonts.load_font_data(REGULAR_FONT.to_vec());
    fonts.load_font_data(BOLD_FONT.to_vec());

    fonts
}

fn warning_badge(item: &Item) -> String {
    let badge = match (item.is_projected, item.trend) {
        (true, _) => PROJECTED_BADGE,
        (_, Trend::Lowering) => LOWERING_BADGE,
        (_, Trend::Unstable) => UNSTABLE_BADGE,
        (_, Trend::Other) => return String::new(),
    };

    badge.replacen("<svg ", BADGE_PLACEMENT, 1)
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

fn escape_xml(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

fn shorten_number(amount: i64) -> String {
    let (short_amount, unit) = match amount {
        1_000_000.. => ((amount as f64 / 10_000.0).round() / 100.0, "M"),
        1_000.. => ((amount as f64 / 100.0).round() / 10.0, "K"),
        _ => (amount as f64, ""),
    };

    format!("{short_amount}{unit}")
}

pub fn format_robux(amount: i64) -> String {
    let digits = amount.to_string();
    let mut formatted = String::new();

    for (position, digit) in digits.chars().enumerate() {
        if position > 0 && (digits.len() - position).is_multiple_of(3) {
            formatted.push(',');
        }
        formatted.push(digit);
    }

    formatted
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
        .replace("{warning}", &warning_badge(item))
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
    let thumbnail = Arc::new(thumbnail);
    let font_resolver = FontdbResolver::new(load_fonts);
    let resolvers = Resolvers {
        image_href: ImageHrefResolver {
            resolve_string: Box::new(move |_, _, _| Some(ImageKind::PNG(thumbnail.clone()))),
            ..Default::default()
        },
        font: &font_resolver,
    };

    let tree = Tree::from_str(&fill_template(card), &Options::default(), &resolvers)?;
    let size = tree
        .size()
        .to_int_size()
        .scale_by(IMAGE_SCALE)
        .ok_or("The deal card has no size")?;
    let mut picture = Pixmap::new(size.width(), size.height()).ok_or("The deal card is empty")?;

    resvg::render(
        &tree,
        Transform::from_scale(IMAGE_SCALE, IMAGE_SCALE),
        &mut picture.as_mut(),
    );

    Ok(picture.encode_png()?)
}

#[cfg(test)]
#[path = "../tests/card.rs"]
mod tests;
