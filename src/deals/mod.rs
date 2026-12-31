//! Everything for deal alerts.
//!
//! `mod.rs` is the front door of a folder in Rust.
//! Each `mod` line below adds one file or subfolder to the program.

mod alerts;
mod deals_menu;
mod deals_notifier;
mod deals_settings;
mod tracking;

pub const FEATURE: &str = "deals";

pub use deals_menu::{build_form, build_page, run_action, summarize};
pub use deals_notifier::Notifier;
pub use deals_settings::is_enabled;
