//! Everything for trade alerts: inbound, countered, completed, declined
//! and expired.
//!
//! The browser extension notices the changes and reports them here.
//! Nothing here can accept, decline or send a trade.

mod trades_card;
mod trades_details;
mod trades_menu;
mod trades_message;
mod trades_notifier;
mod trades_offer;
mod trades_store;

pub const FEATURE: &str = "trades";

pub use trades_menu::{is_enabled, switch};
pub use trades_notifier::{Notifier, TradeReport};
