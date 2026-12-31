//! Chooses the phone notification, and the text, color and buttons of a trade alert.

use serde::Deserialize;
use serde_json::{Value, json};
use crate::discord::{PICTURE_URL, build_buttons};
use crate::picture::shorten_with_decimals;

const INBOUND_COLOR: u32 = 0x4752c4;
const COUNTERED_COLOR: u32 = 0xa16207;
const COMPLETED_COLOR: u32 = 0x1a7f45;
const DECLINED_COLOR: u32 = 0xc9363a;
const EXPIRED_COLOR: u32 = 0x4e5058;

#[derive(Clone, Copy, PartialEq, Debug, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TradeAlert {
    Inbound,
    Countered,
    Completed,
    Declined,
    Expired,
}

pub struct TradeMessage<'trade> {
    pub alert: TradeAlert,
    pub username: &'trade str,
    pub partner_id: u64,
    pub give_value: i64,
    pub get_value: i64,
    pub gain_percent: f64,
    pub expires_at: Option<u64>,
}

impl TradeAlert {
    pub fn label(self) -> &'static str {
        match self {
            TradeAlert::Inbound => "Inbound",
            TradeAlert::Countered => "Countered",
            TradeAlert::Completed => "Completed",
            TradeAlert::Declined => "Declined",
            TradeAlert::Expired => "Expired",
        }
    }

    pub fn title(self) -> String {
        format!("Trade {}", self.label())
    }

    pub fn color(self) -> u32 {
        match self {
            TradeAlert::Inbound => INBOUND_COLOR,
            TradeAlert::Countered => COUNTERED_COLOR,
            TradeAlert::Completed => COMPLETED_COLOR,
            TradeAlert::Declined => DECLINED_COLOR,
            TradeAlert::Expired => EXPIRED_COLOR,
        }
    }

    fn action(self) -> &'static str {
        match self {
            TradeAlert::Inbound => " sent you a trade",
            TradeAlert::Countered => " countered your trade",
            TradeAlert::Completed => " completed a trade with you",
            TradeAlert::Declined => " declined your trade",
            TradeAlert::Expired => "'s trade with you expired",
        }
    }

    fn roblox_tab(self) -> &'static str {
        match self {
            // A counter is a new offer, so it waits in the inbound tab.
            TradeAlert::Inbound | TradeAlert::Countered => "Inbound",
            TradeAlert::Completed => "Completed",
            TradeAlert::Declined | TradeAlert::Expired => "Inactive",
        }
    }
}

pub fn describe_values(message: &TradeMessage) -> String {
    format!(
        "{} v {} ({:+.1}%)",
        shorten_with_decimals(message.give_value),
        shorten_with_decimals(message.get_value),
        message.gain_percent
    )
}

pub fn build_message(message: &TradeMessage) -> Value {
    let alert = message.alert;
    let expiry = match message.expires_at {
        Some(expires_at) => format!("\n-# Expires <t:{expires_at}:R>"),
        None => String::new(),
    };
    let username = message.username.replace('_', "\\_");
    let profile_url = format!("https://www.rolimons.com/player/{}", message.partner_id);
    let trades_url = format!("https://www.roblox.com/trades?tab={}", alert.roblox_tab());

    // Nobody is mentioned, because a player could be named "everyone".
    json!({
        "content": format!("{} {}", alert.title(), describe_values(message)),
        "allowed_mentions": { "parse": [] },
        "embeds": [{
            "color": alert.color(),
            "description": format!("@{username}{}{expiry}", alert.action()),
            "image": { "url": PICTURE_URL },
        }],
        "components": [build_buttons(&[("Profile", profile_url), ("Roblox", trades_url)])],
    })
}

#[cfg(test)]
#[path = "tests/trades_message.rs"]
mod tests;
