//! Alerts about the limiteds you own or track: sales, value and RAP changes, and flags.
//!
//! It checks your public inventory every minute, so it needs no login.
//! The browser extension adds the exact price when something sells.

mod items_inventory;
mod items_menu;
mod items_message;
mod items_notifier;
mod items_search;
mod items_settings;
mod items_snapshot;

pub const FEATURE: &str = "items";

pub use items_menu::{build_page, build_track_form, run_action, summarize};
pub use items_notifier::{Notifier, SaleReport, note_trade};
pub use items_search::{find_matches, read_name, read_short_name};
pub use items_settings::is_enabled;
pub use items_snapshot::{OwnedItem, list_owned_items};
