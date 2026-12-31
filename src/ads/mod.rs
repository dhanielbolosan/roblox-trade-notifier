//! Alerts about Rolimon's trade ads that ask for your items.
//!
//! Most ads are noise, so `ads_filter.rs` decides which ones are worth it.
//! Nothing here can send a trade.

mod ads_feed;
mod ads_filter;
mod ads_menu;
mod ads_message;
mod ads_notifier;
mod ads_settings;
mod ads_store;

pub const FEATURE: &str = "ads";

pub use ads_menu::{build_form, build_page, run_action, summarize};
pub use ads_notifier::Notifier;
pub use ads_settings::is_enabled;
