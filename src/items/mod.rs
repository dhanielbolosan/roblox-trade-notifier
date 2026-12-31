//! Alerts about the limiteds you own or track: sales, value and RAP changes, and flags.
//!
//! It checks your public inventory every minute, so it needs no login.
//! The browser extension adds the exact price when something sells.

mod items_commands;
mod items_inventory;
mod items_message;
mod items_notifier;
mod items_search;
mod items_settings;
mod items_snapshot;

pub const FEATURE: &str = "items";

pub use items_commands::{build_command, run_command, suggest_items};
pub use items_notifier::{Notifier, SaleReport, note_trade};
pub use items_settings::is_enabled;
