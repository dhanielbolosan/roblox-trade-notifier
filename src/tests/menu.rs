//! Tests for `menu.rs`. Run them with `cargo test`.

use super::*;

#[test]
fn reads_buttons_lists_and_forms() {
    let read = |data: Value| Action::read(&data).unwrap();

    let button = read(json!({ "custom_id": "home:deals:switch" }));
    assert_eq!(
        (button.page.as_str(), button.feature.as_str()),
        ("home", "deals")
    );
    assert_eq!(
        (button.name.as_str(), button.argument.as_str()),
        ("switch", "")
    );

    let list = read(json!({ "custom_id": "items:items:mute", "values": ["5", "6"] }));
    assert_eq!(list.values, ["5", "6"]);

    let form = read(json!({
        "custom_id": "deals:deals:budget",
        "components": [
            { "type": 18, "component": { "type": 4, "value": "1,000" } },
            { "type": 18, "component": { "type": 4, "value": "off" } },
        ],
    }));
    assert_eq!(form.values, ["1,000", "off"]);

    assert_eq!(Action::read(&json!({ "custom_id": "home" })), None);
}
