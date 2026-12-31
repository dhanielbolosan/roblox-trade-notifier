//! Tests for `ads_menu.rs`. Run them with `cargo test`.

use serde_json::json;
use super::*;

fn set_profit(settings: &mut Settings, text: &str) -> Result<(), Box<dyn Error>> {
    let action = Action::read(&json!({ "custom_id": "ads:ads:profit:9", "values": [text] }));

    change_setting(settings, &action.unwrap())
}

#[test]
fn an_item_is_off_until_it_gets_a_number() {
    let mut settings = Settings::default();
    let item = OwnedItem {
        id: 9,
        name: "Hat".to_string(),
        tradable_count: 1,
        is_muted: false,
    };
    assert_eq!(describe_item(&item, &settings), "Hat Off");

    for (text, description) in [
        ("+3,000", "Hat ⬇️ **+3,000**"),
        ("-100000", "Hat ⬇️ **-100,000**"),
        ("0", "Hat ⬇️ **+0**"),
        (" Off ", "Hat Off"),
    ] {
        set_profit(&mut settings, text).unwrap();
        assert_eq!(describe_item(&item, &settings), description);
    }

    for text in ["", "3k", "99999999999"] {
        assert!(set_profit(&mut settings, text).is_err());
    }
}

#[test]
fn upgrades_are_separate_from_downgrades() {
    let mut settings = Settings::default();
    let choice = json!({ "custom_id": "ads:ads:upgrades", "values": ["9"] });
    change_setting(&mut settings, &Action::read(&choice).unwrap()).unwrap();
    let item = OwnedItem {
        id: 9,
        name: "Hat".to_string(),
        tradable_count: 1,
        is_muted: false,
    };

    assert_eq!(describe_item(&item, &settings), "Hat ⬆️");
}

#[test]
fn settings_saved_before_upgrades_existed_still_load() {
    let settings: Settings =
        serde_json::from_str(r#"{"is_enabled": false, "minimum_profits": {"9": 5}}"#).unwrap();

    assert!(!settings.is_enabled && settings.minimum_profits.len() == 1);
    assert_eq!(settings.upgrade_ids, Settings::default().upgrade_ids);
}

#[test]
fn the_win_limit_is_a_percent_or_off() {
    assert_eq!(read_max_win("25%").unwrap(), Some(25));
    assert_eq!(read_max_win("Off").unwrap(), None);
    assert!(read_max_win("0").is_err() && read_max_win("a lot").is_err());
}
