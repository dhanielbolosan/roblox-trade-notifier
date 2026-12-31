//! Tests for `items_snapshot.rs`. Run them with `cargo test`.

use serde_json::json;
use super::*;

const WAIT_SECONDS: i64 = EXPLANATION_WAIT.as_secs() as i64;

fn build_copy(id: u64, item_id: u64, name: &str) -> ItemCopy {
    ItemCopy {
        id,
        item_id,
        name: name.to_string(),
        rap: 0,
        is_on_hold: false,
    }
}

fn build_values(rap: i64, value: i64, projected: i64, rare: i64) -> ItemValues {
    let details = json!(["Egg", "", rap, value, value, 2, 2, projected, -1, rare, 1]);

    HashMap::from([("5".to_string(), details.as_array().unwrap().clone())])
}

fn start_with_an_egg() -> Snapshot {
    let mut snapshot = Snapshot::default();
    let values = build_values(1000, 1200, -1, -1);
    snapshot.update(
        vec![build_copy(1, 5, "Egg")],
        &values,
        &Settings::default(),
        0,
    );

    snapshot
}

fn read_texts(snapshot: &Snapshot) -> Vec<&str> {
    snapshot
        .waiting_alerts
        .iter()
        .map(|alert| alert.text.as_str())
        .collect()
}

fn update_egg(snapshot: &mut Snapshot, values: &ItemValues, settings: &Settings) {
    snapshot.update(vec![build_copy(1, 5, "Egg")], values, settings, 60);
}

#[test]
fn stays_quiet_at_first_and_when_nothing_changed() {
    let mut snapshot = start_with_an_egg();
    let values = build_values(1000, 1200, -1, -1);
    update_egg(&mut snapshot, &values, &Settings::default());
    update_egg(&mut snapshot, &HashMap::new(), &Settings::default());

    assert!(snapshot.waiting_alerts.is_empty());
}

#[test]
fn puts_every_change_of_an_item_in_one_alert() {
    let mut snapshot = start_with_an_egg();
    let values = build_values(1100, 1500, 1, 1);
    update_egg(&mut snapshot, &values, &Settings::default());

    assert_eq!(
        read_texts(&snapshot),
        ["Value 1,200 → 1,500 (+25.0%)\n⚠️ Projected\n💎 Rare\nRAP 1,000 → 1,100 (+10.0%)"]
    );
}

#[test]
fn every_rap_change_alerts() {
    let mut snapshot = start_with_an_egg();
    let values = build_values(1001, 1200, -1, -1);
    update_egg(&mut snapshot, &values, &Settings::default());

    assert_eq!(read_texts(&snapshot), ["RAP 1,000 → 1,001 (+0.1%)"]);
}

#[test]
fn a_muted_item_is_silent_and_stays_silent_about_the_past() {
    let mut snapshot = start_with_an_egg();
    let mut settings = Settings::default();
    settings.switch_item(5, false);
    let values = build_values(2000, 3000, 1, -1);
    update_egg(&mut snapshot, &values, &settings);
    snapshot.record_sale("Egg", 700, &settings);
    assert!(snapshot.waiting_alerts.is_empty());

    settings.switch_item(5, true);
    update_egg(&mut snapshot, &values, &settings);
    assert!(snapshot.waiting_alerts.is_empty());
}

#[test]
fn an_unexplained_item_alerts_after_a_wait() {
    let mut snapshot = start_with_an_egg();
    let settings = Settings::default();
    snapshot.update(vec![], &HashMap::new(), &settings, 60);
    assert!(snapshot.waiting_alerts.is_empty());

    snapshot.update(vec![], &HashMap::new(), &settings, 60 + WAIT_SECONDS);
    snapshot.update(vec![], &HashMap::new(), &settings, 120 + WAIT_SECONDS);
    assert_eq!(read_texts(&snapshot), ["Sold or traded"]);
}

#[test]
fn an_item_that_comes_back_is_not_sold() {
    let mut snapshot = start_with_an_egg();
    let settings = Settings::default();
    snapshot.update(vec![], &HashMap::new(), &settings, 60);
    let values = build_values(1000, 1200, -1, -1);
    update_egg(&mut snapshot, &values, &settings);
    update_egg(&mut snapshot, &values, &settings);

    assert_eq!(snapshot.known_copies().count(), 1);
    assert!(snapshot.waiting_alerts.is_empty());
}

#[test]
fn a_reported_sale_alerts_once_before_or_after_the_item_leaves() {
    let settings = Settings::default();
    for is_reported_first in [true, false] {
        let mut snapshot = start_with_an_egg();
        if is_reported_first {
            snapshot.record_sale("Egg", 9450, &settings);
        }
        snapshot.update(vec![], &HashMap::new(), &settings, 60);
        if !is_reported_first {
            snapshot.record_sale("Egg", 9450, &settings);
        }
        snapshot.record_sale("Egg", 9450, &settings);
        snapshot.update(vec![], &HashMap::new(), &settings, 60 + WAIT_SECONDS);

        assert_eq!(read_texts(&snapshot), ["Sold for 9,450 a/t"]);
    }
}

#[test]
fn a_traded_item_is_silent() {
    let mut snapshot = start_with_an_egg();
    let settings = Settings::default();
    snapshot.explain_departure("Egg");
    snapshot.update(vec![], &HashMap::new(), &settings, 60);
    snapshot.update(vec![], &HashMap::new(), &settings, 60 + WAIT_SECONDS);

    assert!(snapshot.waiting_alerts.is_empty());
    assert_eq!(snapshot.known_copies().count(), 0);
}

#[test]
fn a_tracked_item_alerts_without_being_owned() {
    let mut snapshot = Snapshot::default();
    let mut settings = Settings::default();
    settings.tracked_items.insert(5, "Egg".to_string());
    snapshot.update(vec![], &build_values(1000, 1200, -1, -1), &settings, 0);
    assert!(snapshot.waiting_alerts.is_empty());

    snapshot.update(vec![], &build_values(1000, 1500, -1, -1), &settings, 60);
    assert_eq!(read_texts(&snapshot), ["Value 1,200 → 1,500 (+25.0%)"]);
}

#[test]
fn a_mute_ends_quietly_once_the_item_is_gone() {
    let mut snapshot = start_with_an_egg();
    let mut settings = Settings::default();
    settings.switch_item(5, false);

    snapshot.update(Vec::new(), &HashMap::new(), &settings, 60);
    settings.forget_old_mutes(&snapshot);
    assert!(settings.is_muted(5));

    snapshot.update(Vec::new(), &HashMap::new(), &settings, 60 + WAIT_SECONDS);
    settings.forget_old_mutes(&snapshot);
    assert!(!settings.is_muted(5));
    assert!(snapshot.waiting_alerts.is_empty());
}

#[test]
fn copies_on_hold_are_owned_but_not_tradable() {
    let mut held_copy = build_copy(2, 5, "Egg");
    held_copy.is_on_hold = true;
    let mut held_hat = build_copy(3, 6, "Hat");
    held_hat.is_on_hold = true;
    let snapshot = Snapshot {
        copies: vec![build_copy(1, 5, "Egg"), held_copy, held_hat],
        ..Snapshot::default()
    };

    let owned_items = snapshot.list_owned_items(&Settings::default());

    let counts: Vec<(u64, usize)> = owned_items
        .iter()
        .map(|item| (item.id, item.tradable_count))
        .collect();
    assert_eq!(counts, [(5, 1), (6, 0)]);
}
