//! Tests for `items_search.rs`. Run them with `cargo test`.

use super::*;

#[test]
fn finds_a_short_name_first_then_parts_of_names() {
    let values: ItemValues = serde_json::from_str(
        r#"{
            "1": ["Playful Vampire", "PV"],
            "2": ["Vampire Cape", ""],
            "3": ["Pvc Pipe", ""]
        }"#,
    )
    .unwrap();
    let find = |search: &str| -> Vec<u64> {
        let matches = find_matches(&values, search);
        matches.into_iter().map(|(item_id, _)| item_id).collect()
    };

    assert_eq!(find(" pv "), [1]);
    assert_eq!(find("vampire cape"), [2]);
    assert_eq!(find("vampire"), [2, 1]);
    assert!(find("hat").is_empty() && find("").is_empty());
}
