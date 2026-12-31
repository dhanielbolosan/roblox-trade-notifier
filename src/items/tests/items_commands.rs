//! Tests for `items_commands.rs`. Run them with `cargo test`.

use super::*;
use crate::items::items_snapshot::ItemDetails;
use crate::rolimons::Trend;

fn build_snapshot() -> Snapshot {
    let build_copy = |id: u64, item_id: u64, name: &str| ItemCopy {
        id,
        item_id,
        name: name.to_string(),
        rap: 300,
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

#[test]
fn mutes_an_item_by_name_or_picked_id() {
    let mut snapshot = build_snapshot();
    let values = ItemValues::new();
    let mut settings = Settings::default();
    let mut run = |name: &str, search: &str| {
        let title = change_settings(
            &mut settings,
            &mut snapshot,
            &values,
            name,
            Some(&json!(search)),
        );
        (title.ok(), settings.muted_ids.clone())
    };

    assert_eq!(
        run("off", "golden"),
        (Some("Golden Egg: off".to_string()), vec![5])
    );
    assert_eq!(run("off", "6").1, [5, 6]);
    assert_eq!(run("on", "5").1, [6]);
    assert_eq!(run("off", "egg"), (None, vec![6]));
    assert_eq!(run("off", "hat"), (None, vec![6]));
}

#[test]
fn shows_items_with_values_and_mutes() {
    let mut settings = Settings::default();
    settings.switch_item(6, false);

    assert_eq!(
        describe_everything(&build_snapshot(), &settings),
        "**Alerts:** on\n\n\
        **Golden Egg** ×2\n13.00K, RAP 12.77K\n\
        **Silver Egg** 🔕\nRAP 300"
    );
}

#[test]
fn tracks_and_untracks_an_item_you_do_not_own() {
    let mut snapshot = build_snapshot();
    let mut settings = Settings::default();
    let values: ItemValues = serde_json::from_str(
        r#"{"9": ["Playful Vampire", "PV", 41257, 42000, 42000, 3, 2, -1, -1, -1, 1]}"#,
    )
    .unwrap();
    let mut run = |settings: &mut Settings, name: &str| {
        let search = json!("pv");
        change_settings(settings, &mut snapshot, &values, name, Some(&search)).unwrap()
    };

    assert_eq!(run(&mut settings, "track"), "Tracking Playful Vampire");
    assert!(settings.tracked_items.contains_key(&9));
    assert_eq!(run(&mut settings, "off"), "Playful Vampire: off");
    assert_eq!(
        run(&mut settings, "untrack"),
        "Stopped tracking Playful Vampire"
    );
    assert!(settings.tracked_items.is_empty() && settings.muted_ids.is_empty());

    run(&mut settings, "track");
    let text = describe_everything(&snapshot, &settings);
    assert!(text.ends_with("__Tracking__\n**Playful Vampire**\n42.00K, RAP 41.26K"));
}
