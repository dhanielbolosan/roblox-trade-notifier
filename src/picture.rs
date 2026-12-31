//! Turns a design into a PNG picture. Every feature's cards are drawn here.
//!
//! It also has the small pieces the cards share: fonts, warning badges and
//! short numbers like 4.9K.

use std::collections::HashMap;
use std::error::Error;
use std::sync::Arc;
use resvg::tiny_skia::{Pixmap, Transform};
use resvg::usvg::fontdb::Database;
use resvg::usvg::{FontdbResolver, ImageHrefResolver, ImageKind, Options, Resolvers, Tree};
use crate::rolimons::Trend;

const REGULAR_FONT: &[u8] = include_bytes!("../assets/NotoSans-Regular.ttf");
const BOLD_FONT: &[u8] = include_bytes!("../assets/NotoSans-Bold.ttf");
const PROJECTED_BADGE: &str = include_str!("../assets/badges/projected.svg");
const LOWERING_BADGE: &str = include_str!("../assets/badges/lowering.svg");
const UNSTABLE_BADGE: &str = include_str!("../assets/badges/unstable.svg");
const IMAGE_SCALE: f32 = 2.0;

fn load_fonts() -> Database {
    let mut fonts = Database::new();
    fonts.load_font_data(REGULAR_FONT.to_vec());
    fonts.load_font_data(BOLD_FONT.to_vec());

    fonts
}

pub fn warning_badge(is_projected: bool, trend: Trend, placement: &str) -> String {
    let badge = match (is_projected, trend) {
        (true, _) => PROJECTED_BADGE,
        (_, Trend::Lowering) => LOWERING_BADGE,
        (_, Trend::Unstable) => UNSTABLE_BADGE,
        (_, Trend::Other) => return String::new(),
    };

    badge.replacen("<svg ", placement, 1)
}

pub fn escape_xml(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

pub fn shorten_number(amount: i64) -> String {
    let (short_amount, unit) = match amount {
        1_000_000.. => ((amount as f64 / 10_000.0).round() / 100.0, "M"),
        1_000.. => ((amount as f64 / 100.0).round() / 10.0, "K"),
        _ => (amount as f64, ""),
    };

    format!("{short_amount}{unit}")
}

pub fn shorten_with_decimals(amount: i64) -> String {
    match amount {
        1_000_000.. => format!("{:.2}M", amount as f64 / 1_000_000.0),
        1_000.. => format!("{:.2}K", amount as f64 / 1_000.0),
        _ => amount.to_string(),
    }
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

pub fn draw_picture(
    design: &str,
    images: HashMap<String, Vec<u8>>,
) -> Result<Vec<u8>, Box<dyn Error>> {
    let images: HashMap<String, Arc<Vec<u8>>> = images
        .into_iter()
        .map(|(name, image)| (name, Arc::new(image)))
        .collect();
    let font_resolver = FontdbResolver::new(load_fonts);
    let resolvers = Resolvers {
        image_href: ImageHrefResolver {
            resolve_string: Box::new(move |name, _, _| {
                images.get(name).cloned().map(ImageKind::PNG)
            }),
            ..Default::default()
        },
        font: &font_resolver,
    };

    let tree = Tree::from_str(design, &Options::default(), &resolvers)?;
    let size = tree
        .size()
        .to_int_size()
        .scale_by(IMAGE_SCALE)
        .ok_or("The picture has no size")?;
    let mut picture = Pixmap::new(size.width(), size.height()).ok_or("The picture is empty")?;

    resvg::render(
        &tree,
        Transform::from_scale(IMAGE_SCALE, IMAGE_SCALE),
        &mut picture.as_mut(),
    );

    Ok(picture.encode_png()?)
}

#[cfg(test)]
#[path = "tests/picture.rs"]
mod tests;
