//! Posts your own trade ads on Rolimon's, when you ask or on a timer.
//!
//! This only posts ads. Nothing here can send or accept a trade.

mod my_ads_command;
mod my_ads_menu;
mod my_ads_poster;
mod my_ads_schedule;
mod my_ads_settings;

pub const FEATURE: &str = "my_ads";

pub use my_ads_command::{build_choices, build_commands, read_command};
pub use my_ads_menu::{build_form, build_page, run_action, summarize};
pub use my_ads_poster::{Account, Poster};
