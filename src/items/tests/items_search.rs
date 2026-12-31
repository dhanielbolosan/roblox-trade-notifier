//! Tests for `items_search.rs`. Run them with `cargo test`.

use super::*;

fn build_items() -> Vec<KnownItem> {
    let values: ItemValues = serde_json::from_str(
        r#"{"1": ["Playful Vampire", "PV"], "2": ["Vampire Cape", ""], "3": ["Pvc Pipe", ""]}"#,
    )
    .unwrap();

    list_all(&values)
}

#[test]
fn finds_items_by_short_name_name_or_id() {
    let items = build_items();
    let find = |search: &str| find_item(&items, search).ok().map(|item| item.id);

    assert_eq!(find("pv"), Some(1));
    assert_eq!(find("2"), Some(2));
    assert_eq!(find("playful"), Some(1));
    assert_eq!(find("Vampire Cape"), Some(2));
    assert_eq!(find("vampire"), None);
    assert_eq!(find("hat"), None);
}

#[test]
fn suggests_the_short_name_first() {
    let suggestions = build_suggestions(build_items(), "pv");

    assert_eq!(
        suggestions,
        [
            json!({ "name": "Playful Vampire (PV)", "value": "1" }),
            json!({ "name": "Pvc Pipe", "value": "3" }),
        ]
    );
}
