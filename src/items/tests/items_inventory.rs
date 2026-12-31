//! Tests for `items_inventory.rs`. Run them with `cargo test`.

use super::*;

fn build_copy(id: u64, item_id: u64) -> ItemCopy {
    ItemCopy {
        id,
        item_id,
        name: "Hat".to_string(),
        rap: 0,
        is_on_hold: false,
    }
}

#[test]
fn looks_up_only_items_that_roblox_left_out() {
    let mut snapshot = Snapshot::default();
    snapshot.copies = vec![build_copy(1, 10), build_copy(2, 20)];
    snapshot.received_item_ids = vec![40];
    let player_items: PlayerItems =
        serde_json::from_str(r#"{"playerAssets": {"10": [1], "30": [3]}}"#).unwrap();

    let item_ids = find_unlisted_items(&[build_copy(1, 10)], &snapshot, &player_items);

    assert_eq!(item_ids, BTreeSet::from([20, 30, 40]));
}

#[test]
fn drops_only_faces_that_rolimons_does_not_list() {
    let faces = [build_copy(1, 10), build_copy(2, 10)];
    let mut copies = vec![build_copy(1, 10), build_copy(2, 10), build_copy(3, 30)];
    let player_items: PlayerItems =
        serde_json::from_str(r#"{"playerAssets": {"10": [2]}}"#).unwrap();

    remove_leftover_faces(&mut copies, &faces, &player_items);

    assert_eq!(copies, [build_copy(2, 10), build_copy(3, 30)]);
}
