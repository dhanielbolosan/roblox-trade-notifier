//! Settings for the browser extension, which lives in the `extension/` folder.
//!
//! The extension shows item values on Roblox pages. It asks for these
//! settings every minute, so you can change them from Discord.

mod extension_commands;
mod extension_settings;

pub const FEATURE: &str = "extension";

pub use extension_commands::{build_command, run_command};
pub use extension_settings::load_hidden_parts;
