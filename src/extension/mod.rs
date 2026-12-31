//! Settings for the browser extension, which lives in the `extension/` folder.
//!
//! The extension shows item values on Roblox pages. It asks for these
//! settings every minute, so you can change them from Discord.

mod extension_menu;
mod extension_settings;

pub const FEATURE: &str = "extension";

pub use extension_menu::{build_page, run_action, summarize};
pub use extension_settings::load_hidden_parts;
