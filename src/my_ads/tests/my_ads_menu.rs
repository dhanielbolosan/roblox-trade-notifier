//! Tests for `my_ads_menu.rs`. Run them with `cargo test`.

use serde_json::json;
use super::*;

const MAX_MESSAGE_PARTS: usize = 40;
const PARTS_AROUND_PAGE: usize = 5;

fn build_values() -> ItemValues {
    serde_json::from_str(
        r#"{
            "1": ["Desert Scout", "Desert", 21000, -1, 21000],
            "2": ["Pinstripe Fedora", "Pinstripe", 13000, 14000, 14000],
            "3": ["Playful Vampire", "PV", 41000, 42000, 42000],
            "4": ["Vampire Cape", "", 100, -1, 100]
        }"#,
    )
    .unwrap()
}

fn save(
    settings: &mut Settings,
    id: &str,
    robux: &str,
    want: &str,
    tags: &[&str],
) -> Result<(), Box<dyn Error>> {
    let form = json!({
        "custom_id": id,
        "components": [
            { "component": { "values": ["1", "2"] } },
            { "component": { "value": robux } },
            { "component": { "value": want } },
            { "component": { "values": tags } },
        ],
    });

    change_settings(
        settings,
        &Action::read(&form).unwrap(),
        &[],
        &build_values(),
    )
}

fn save_new(robux: &str, want: &str, tags: &[&str]) -> Result<SavedAd, Box<dyn Error>> {
    let mut settings = Settings::default();
    save(&mut settings, "my_ads:my_ads:save", robux, want, tags)?;

    Ok(settings.ads.remove(0))
}

#[test]
fn reads_a_new_ad() {
    let ad = save_new("1,000", "pv, Vampire Cape,", &["upgrade"]).unwrap();

    assert_eq!((ad.id, ad.give_robux), (1, 1000));
    assert_eq!((ad.give_ids, ad.want_ids), (vec![1, 2], vec![3, 4]));
    assert_eq!(ad.want_tags, ["upgrade"]);
}

#[test]
fn each_side_has_four_slots_and_robux_has_a_limit() {
    assert!(save_new("", "pv", &["any", "adds", "rap"]).is_ok());
    assert!(save_new("", "pv", &["any", "adds", "rap", "robux"]).is_err());
    assert!(save_new("", "", &[]).is_err());

    assert!(save_new("17000", "pv", &[]).is_ok());
    for robux in ["17001", "-5", "lots"] {
        assert!(save_new(robux, "pv", &[]).is_err());
    }
}

#[test]
fn an_unclear_name_lists_what_it_could_be() {
    let error = save_new("", "vampire", &[]).err().unwrap().to_string();

    assert_eq!(error, "\"vampire\" could be Vampire Cape, Playful Vampire");
    assert!(save_new("", "zzz", &[]).is_err());
}

#[test]
fn editing_keeps_the_switch_and_last_post() {
    let mut settings = Settings::default();
    save(&mut settings, "my_ads:my_ads:save", "", "pv", &[]).unwrap();
    settings.ads[0].is_auto = true;
    settings.ads[0].posted_at = Some(5);
    save(&mut settings, "my_ads:my_ads:save:1", "", "", &["adds"]).unwrap();

    let ad = &settings.ads[0];
    assert!(ad.is_auto && ad.want_ids.is_empty() && settings.ads.len() == 1);
    assert_eq!((ad.id, ad.posted_at), (1, Some(5)));
}

#[test]
fn describes_an_ad() {
    let ad = save_new("1000", "pv", &["upgrade"]).unwrap();
    let description = describe_ad(&ad, &Settings::default(), &[], true, &build_values());

    assert_eq!(
        description,
        "**PV + Upgrade**\n36.00K v 42.00K (+16.7%)\n-# Desert + Pinstripe + 1,000 Robux"
    );
}

#[test]
fn the_timer_stays_under_the_daily_limit() {
    let mut settings = Settings::default();
    let mut save = |minutes: &str, hours: &str| {
        save_timer(&mut settings, &[minutes.to_string(), hours.to_string()])
    };

    assert!(save("15", "8-23").is_ok() && save("30", "All day").is_ok());
    for (minutes, hours) in [
        ("20", "all day"),
        ("14", "8-9"),
        ("30", "23-8"),
        ("30", "x"),
    ] {
        assert!(save(minutes, hours).is_err());
    }
    assert_eq!((settings.wait_minutes, settings.end_hour), (30, 24));
}

fn count_parts(part: &Value) -> usize {
    let inner_parts = part["components"].as_array().into_iter().flatten();

    1 + inner_parts.map(count_parts).sum::<usize>()
}

#[test]
fn a_full_page_fits_in_one_message() {
    let mut settings = Settings::default();
    for _ in 0..MAX_ADS {
        save(&mut settings, "my_ads:my_ads:save", "", "pv", &[]).unwrap();
    }
    assert!(save(&mut settings, "my_ads:my_ads:save", "", "pv", &[]).is_err());

    let page = fill_page(&settings, &[], &build_values(), 0);
    let part_count: usize = page.iter().map(count_parts).sum();
    assert!(part_count + PARTS_AROUND_PAGE <= MAX_MESSAGE_PARTS);
}
