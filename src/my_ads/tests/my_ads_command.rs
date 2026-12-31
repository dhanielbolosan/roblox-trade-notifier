//! Tests for `my_ads_command.rs`. Run them with `cargo test`.

use super::*;
use crate::my_ads::my_ads_settings::SavedAd;

#[test]
fn commands_find_the_ad_you_picked_or_typed() {
    let values: ItemValues =
        serde_json::from_str(r#"{ "9": ["Playful Vampire", "PV"], "8": ["Crown", ""] }"#).unwrap();
    let build_ad = |id: u64, want_id: u64| SavedAd {
        id,
        want_ids: vec![want_id],
        want_tags: vec!["upgrade".to_string()],
        ..SavedAd::default()
    };
    let settings = Settings {
        ads: vec![build_ad(1, 9), build_ad(2, 8)],
        ..Settings::default()
    };
    let choose = |typed_text: &str| {
        let data = json!({
            "name": "ad",
            "options": [{ "name": "post", "options": [{ "name": "ad", "value": typed_text }] }],
        });
        choose_action(&data, &settings, &values).map(|action| (action.name, action.argument))
    };

    let post = |ad_id: &str| ("post".to_string(), ad_id.to_string());
    assert_eq!(choose("2").unwrap(), post("2"));
    assert_eq!(choose("pv").unwrap(), post("1"));
    assert!(choose("upgrade").is_err() && choose("7").is_err());

    let page = choose_action(&json!({ "name": "ads" }), &settings, &values).unwrap();
    assert_eq!(page.name, OPEN);
}
