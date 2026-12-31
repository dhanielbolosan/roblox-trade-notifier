//! Tests for `my_ads_poster.rs`. Run them with `cargo test`.

use super::*;

const NOW: i64 = 1000;

fn build_ad() -> SavedAd {
    SavedAd {
        id: 1,
        give_ids: vec![5],
        want_ids: vec![9],
        want_tags: vec!["upgrade".to_string()],
        is_auto: true,
        ..SavedAd::default()
    }
}

fn build_settings() -> Settings {
    Settings {
        ads: vec![build_ad()],
        waiting_ids: vec![1],
        problem: Some("Old problem".to_string()),
        ..Settings::default()
    }
}

#[test]
fn faces_are_sent_as_bundles() {
    let values: ItemValues =
        serde_json::from_str(r#"{ "5": ["Hat"], "9": ["Playful Vampire"], "7": ["Gone"] }"#)
            .unwrap();
    let types: ItemTypes = serde_json::from_str(
        r#"{ "success": true, "assets": { "5": ["Hat"] }, "bundles": { "90": ["Playful Vampire"] } }"#,
    )
    .unwrap();

    let message = build_ad_message(&build_ad(), &types, &values).unwrap();
    assert_eq!(
        message,
        json!({
            "player_id": 3,
            "offer": { "items": [{ "item_id": 5, "item_type": 1 }] },
            "request": { "items": [{ "item_id": 90, "item_type": 2 }], "tags": ["upgrade"] },
        })
    );

    let with_robux = SavedAd {
        give_robux: 500,
        ..build_ad()
    };
    let message = build_ad_message(&with_robux, &types, &values).unwrap();
    assert_eq!(message["offer"]["robux"], 500);

    let with_gone_item = SavedAd {
        want_ids: vec![7],
        ..build_ad()
    };
    assert!(matches!(
        build_ad_message(&with_gone_item, &types, &values),
        Err(Refusal::BadAd(_))
    ));
}

fn build_ad_message(
    ad: &SavedAd,
    types: &ItemTypes,
    values: &ItemValues,
) -> Result<Value, Refusal> {
    super::build_ad(ad, 3, types, values)
}

#[test]
fn a_posted_ad_stops_waiting() {
    let mut settings = build_settings();
    record_result(&mut settings, 1, Ok(()), NOW);

    assert_eq!(settings.post_times, [NOW]);
    assert_eq!(settings.ads[0].posted_at, Some(NOW));
    assert!(settings.waiting_ids.is_empty() && settings.problem.is_none());
}

#[test]
fn a_refused_ad_waits_or_stops() {
    let refuse = |status: u16, code: i64| {
        let mut settings = build_settings();
        record_result(&mut settings, 1, Err(read_refusal(status, code)), NOW);
        settings
    };

    let too_soon = refuse(400, 7105);
    assert_eq!(
        (too_soon.try_again_at, too_soon.waiting_ids.len()),
        (1060, 1)
    );

    let busy = refuse(429, 0);
    assert_eq!((busy.try_again_at, busy.waiting_ids.len()), (1900, 1));
    assert_eq!(busy.problem.as_deref(), Some("Rolimon's answered 429"));

    for stopped in [refuse(422, 4), refuse(400, 7104)] {
        assert!(stopped.waiting_ids.is_empty() && !stopped.ads[0].is_auto);
    }
}
