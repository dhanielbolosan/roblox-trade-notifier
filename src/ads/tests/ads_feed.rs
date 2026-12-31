//! Tests for `ads_feed.rs`. Run them with `cargo test`.

use super::*;

#[test]
fn reads_ads_with_and_without_robux_and_tags() {
    let recent_ads: RecentAds = serde_json::from_str(
        r#"{"success": true, "trade_ads": [
            [1, 90, 7, "Player", {"items": [5, 5], "robux": 300}, {"items": [6]}],
            [2, 80, 8, "Other", {"items": [5]}, {"tags": [1, 10]}]
        ]}"#,
    )
    .unwrap();
    let [first_ad, second_ad] = recent_ads.trade_ads.as_slice() else {
        panic!("Expected two ads");
    };

    assert_eq!((first_ad.posted_at, first_ad.player_id), (90, 7));
    assert_eq!((first_ad.offer.items.len(), first_ad.offer.robux), (2, 300));
    assert_eq!(first_ad.request.items, [6]);
    assert!(second_ad.request.items.is_empty());
    assert_eq!(second_ad.request.tags, [1, 10]);
}
