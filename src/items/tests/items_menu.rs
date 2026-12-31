//! Tests for `items_menu.rs`. Run them with `cargo test`.

use serde_json::json;
use super::*;
use crate::items::items_snapshot::{ItemCopy, ItemDetails};
use crate::rolimons::Trend;

fn build_snapshot() -> Snapshot {
    let build_copy = |id: u64, item_id: u64, name: &str| ItemCopy {
        id,
        item_id,
        name: name.to_string(),
        rap: 300,
        is_on_hold: false,
    };
    let details = ItemDetails {
        rap: 12773,
        value: Some(13000),
        is_projected: false,
        is_rare: false,
        trend: Trend::Other,
    };

    let mut snapshot = Snapshot::default();
    snapshot.copies = vec![
        build_copy(1, 5, "Golden Egg"),
        build_copy(2, 5, "Golden Egg"),
        build_copy(3, 6, "Silver Egg"),
    ];
    snapshot.details.insert(5, details);

    snapshot
}

fn build_values() -> ItemValues {
    serde_json::from_str(
        r#"{
            "9": ["Playful Vampire", "PV", 41257, 42000, 42000, 3, 2, -1, -1, -1, 1],
            "10": ["Vampire Cape", "", 100, -1, 100, -1, -1, -1, -1, -1, 1]
        }"#,
    )
    .unwrap()
}

fn run(settings: &mut Settings, snapshot: &mut Snapshot, id: &str, values: &[&str]) -> Vec<Value> {
    let action = Action::read(&json!({ "custom_id": id, "values": values })).unwrap();

    change_settings(&action, settings, snapshot, &build_values()).unwrap()
}

#[test]
fn mutes_exactly_the_chosen_items() {
    let mut settings = Settings::default();
    let mut snapshot = build_snapshot();

    run(
        &mut settings,
        &mut snapshot,
        "items:items:mute",
        &["5", "6"],
    );
    assert_eq!(settings.muted_ids, [5, 6]);
    run(&mut settings, &mut snapshot, "items:items:mute", &["6"]);
    assert_eq!(settings.muted_ids, [6]);

    assert_eq!(
        describe_owned(&snapshot, &settings),
        "Golden Egg ×2 **13,000** (RAP 12,773)\nSilver Egg 🔕 (RAP 300)"
    );
}

#[test]
fn tracks_one_match_and_offers_several() {
    let mut settings = Settings::default();
    let mut snapshot = build_snapshot();

    let rows = run(
        &mut settings,
        &mut snapshot,
        "items:items:track",
        &["vampire"],
    );
    assert_eq!(rows[0]["components"].as_array().unwrap().len(), 2);
    assert!(settings.tracked_items.is_empty());

    run(&mut settings, &mut snapshot, "items:items:track_id:10", &[]);
    run(&mut settings, &mut snapshot, "items:items:track", &["pv"]);
    assert_eq!(settings.tracked_items.len(), 2);

    settings.muted_ids = vec![10];
    run(&mut settings, &mut snapshot, "items:items:keep", &["9"]);
    assert!(settings.muted_ids.is_empty());
    assert_eq!(
        describe_tracked(&snapshot, &settings),
        "Playful Vampire **42,000** (RAP 41,257)"
    );
}
