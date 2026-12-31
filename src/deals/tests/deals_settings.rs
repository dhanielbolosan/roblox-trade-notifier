//! Tests for `deals_settings.rs`. Run them with `cargo test`.

use super::*;

#[test]
fn starts_with_defaults_and_remembers_changes() {
    let new_settings: Settings = serde_json::from_str("{}").unwrap();
    assert_eq!(new_settings, Settings::default());

    for budget in [Budget::Robux(6000), Budget::Balance, Budget::Off] {
        let settings = Settings {
            budget,
            ..Settings::default()
        };
        let saved_text = serde_json::to_string(&settings).unwrap();

        let saved_settings: Settings = serde_json::from_str(&saved_text).unwrap();
        assert_eq!(saved_settings, settings);
    }
}
