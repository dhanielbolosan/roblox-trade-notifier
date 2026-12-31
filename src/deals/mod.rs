//! Everything for deal alerts.
//!
//! `mod.rs` is the front door of a folder in Rust.
//! Each `mod` line below adds one file or subfolder to the program.

mod alerts;
mod deals_commands;
mod deals_notifier;
mod deals_settings;
mod tracking;

pub const FEATURE: &str = "deals";

pub use deals_commands::{build_command, run_command};
pub use deals_notifier::Notifier;
pub use deals_settings::is_enabled;
