//! Tests for `my_ads_schedule.rs`. Run them with `cargo test`.

use super::*;

const NOW: i64 = 1_800_000_000;
const MINUTE_SECONDS: i64 = 60;

fn build_ad(id: u64, is_auto: bool, posted_at: Option<i64>) -> SavedAd {
    SavedAd {
        id,
        is_auto,
        posted_at,
        ..SavedAd::default()
    }
}

fn plan(settings: &Settings) -> Vec<(u64, i64)> {
    plan_posts(settings, |_| true, NOW)
        .into_iter()
        .map(|post| (post.ad_id, (post.post_at - NOW) / MINUTE_SECONDS))
        .collect()
}

#[test]
fn asked_ads_go_first_then_automatic_ones_take_turns() {
    let mut settings = Settings {
        ads: vec![
            build_ad(1, true, Some(NOW - 300)),
            build_ad(2, true, None),
            build_ad(3, false, None),
        ],
        post_times: vec![NOW - 5 * MINUTE_SECONDS],
        ..Settings::default()
    };
    assert_eq!(plan(&settings), [(2, 20), (1, 45)]);

    settings.wait_for_post(3);
    settings.wait_for_post(1);
    settings.wait_for_post(1);
    assert_eq!(plan(&settings), [(3, 10), (1, 25), (2, 50)]);
}

#[test]
fn a_first_ad_goes_out_right_away_unless_an_item_is_gone() {
    let settings = Settings {
        ads: vec![build_ad(1, true, None)],
        ..Settings::default()
    };

    assert_eq!(plan(&settings), [(1, 0)]);
    assert!(plan_posts(&settings, |_| false, NOW).is_empty());
}

#[test]
fn waits_for_the_daily_limit_and_after_a_failure() {
    let mut settings = Settings {
        post_times: (0..60)
            .map(|position| NOW - seconds(DAY) + (position + 30) * MINUTE_SECONDS)
            .collect(),
        ..Settings::default()
    };
    assert_eq!(count_posts_today(&settings, NOW), 60);
    assert_eq!(find_ready_time(&settings, NOW), NOW + 30 * MINUTE_SECONDS);

    settings.post_times.clear();
    settings.try_again_at = NOW + 7;
    assert_eq!(find_ready_time(&settings, NOW), NOW + 7);
}

#[test]
fn automatic_ads_wait_for_your_hours() {
    let settings = Settings {
        start_hour: 8,
        end_hour: 23,
        ..Settings::default()
    };
    let midnight_in_hawaii = 20_000 * seconds(DAY) + 10 * seconds(HOUR);
    let find_open_hour = |hour: i64| {
        let time = midnight_in_hawaii + hour * seconds(HOUR);
        (find_open_time(&settings, time) - midnight_in_hawaii) / seconds(HOUR)
    };

    assert_eq!([7, 8, 22, 23].map(find_open_hour), [8, 8, 22, 32]);
}

#[test]
fn counts_the_ads_a_timer_makes() {
    assert_eq!(count_posts_per_day(25, 0, 24), 57);
    assert_eq!(count_posts_per_day(20, 0, 24), 72);
    assert_eq!(count_posts_per_day(15, 8, 23), 60);
}
