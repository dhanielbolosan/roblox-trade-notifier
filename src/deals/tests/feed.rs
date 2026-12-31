//! Tests for `feed.rs`. Run them with `cargo test`.

use super::*;

const PAGE: &str = r#"<script>var item_details = {"1:5":["Hat",90,100,"H",1,120,120,null,null,"x"],"2:6":["Face",80,100,null,null,null,100,null,null,"x"]};
var item_activity = {"1:5":["Hat",1000,90,100,1,5],"2:6":["Face",1000,80,100,2,6]};</script>"#;

fn test_items() -> HashMap<String, Item> {
    let values: ItemValuesResponse =
        serde_json::from_str(r#"{"items":{"5":["Hat","H",100,120,120,1,0,1,-1,-1,1]}}"#).unwrap();

    read_items(PAGE, &values.items).unwrap()
}

#[test]
fn reads_items_from_the_deals_page() {
    let items = test_items();
    let hat = &items["1:5"];
    let face = &items["2:6"];

    assert_eq!((hat.price, hat.rap, hat.value), (90, 100, Some(120)));
    assert!(hat.is_projected && !hat.is_bundle && hat.trend == Trend::Lowering);
    assert_eq!((face.price, face.value), (80, None));
    assert!(face.is_bundle && !face.is_projected);
}

#[test]
fn applies_only_newer_activity() {
    let mut items = test_items();
    let response: ActivityResponse = serde_json::from_str(
        r#"{"activities":[[900,0,5,1,10],[1001,0,5,1,95],[1002,1,5,1,99],[1003,0,7,1,1]]}"#,
    )
    .unwrap();

    apply_activity(&mut items, &response.activities);

    let hat = &items["1:5"];
    assert_eq!((hat.price, hat.price_changed_at), (95, 1001));
    assert_eq!((hat.rap, hat.rap_changed_at), (99, 1002));
}
