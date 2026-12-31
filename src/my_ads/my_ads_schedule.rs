//! Works out when each ad gets posted.
//!
//! Ads you asked to post go first. Then the automatic ones take turns, and
//! the one posted longest ago goes next. Rolimon's makes you wait 15 minutes
//! between ads, and allows 60 a day.

use std::time::Duration;
use super::my_ads_settings::{HOURS_PER_DAY, SavedAd, Settings};

pub const COOLDOWN: Duration = Duration::from_secs(15 * 60);
pub const MAX_POSTS_PER_DAY: usize = 60;
const MINUTE: Duration = Duration::from_secs(60);
const HOUR: Duration = Duration::from_secs(60 * 60);
const DAY: Duration = Duration::from_secs(24 * 60 * 60);
// Hawaii is 10 hours behind UTC all year.
const TIME_ZONE: Duration = Duration::from_secs(10 * 60 * 60);

pub struct PlannedPost {
    pub ad_id: u64,
    pub post_at: i64,
}

fn seconds(duration: Duration) -> i64 {
    duration.as_secs() as i64
}

pub fn forget_old_posts(settings: &mut Settings, now: i64) {
    settings
        .post_times
        .retain(|posted_at| *posted_at > now - seconds(DAY));
}

pub fn count_posts_today(settings: &Settings, now: i64) -> usize {
    settings
        .post_times
        .iter()
        .filter(|posted_at| **posted_at > now - seconds(DAY))
        .count()
}

pub fn find_ready_time(settings: &Settings, now: i64) -> i64 {
    let after_cooldown = settings
        .post_times
        .last()
        .map_or(now, |posted_at| posted_at + seconds(COOLDOWN));
    let after_daily_limit = settings
        .post_times
        .iter()
        .rev()
        .nth(MAX_POSTS_PER_DAY - 1)
        .map_or(now, |posted_at| posted_at + seconds(DAY));

    now.max(after_cooldown)
        .max(after_daily_limit)
        .max(settings.try_again_at)
}

fn find_open_time(settings: &Settings, time: i64) -> i64 {
    let local_time = time - seconds(TIME_ZONE);
    let time_of_day = local_time.rem_euclid(seconds(DAY));
    let opens_at = settings.start_hour * seconds(HOUR);
    let closes_at = settings.end_hour * seconds(HOUR);

    if time_of_day < opens_at {
        time + opens_at - time_of_day
    } else if time_of_day >= closes_at {
        time + seconds(DAY) + opens_at - time_of_day
    } else {
        time
    }
}

pub fn plan_posts(
    settings: &Settings,
    can_post: impl Fn(&SavedAd) -> bool,
    now: i64,
) -> Vec<PlannedPost> {
    let ready_at = find_ready_time(settings, now);
    let mut last_post_at = settings.post_times.last().copied();
    let mut planned_posts = Vec::new();

    let waiting_ads = settings
        .waiting_ids
        .iter()
        .filter_map(|ad_id| settings.ads.iter().find(|ad| ad.id == *ad_id))
        .filter(|ad| can_post(ad));
    let mut post_at = ready_at;
    for ad in waiting_ads {
        planned_posts.push(PlannedPost {
            ad_id: ad.id,
            post_at,
        });
        last_post_at = Some(post_at);
        post_at += seconds(COOLDOWN);
    }

    let mut automatic_ads: Vec<&SavedAd> = settings
        .ads
        .iter()
        .filter(|ad| ad.is_auto && !settings.waiting_ids.contains(&ad.id) && can_post(ad))
        .collect();
    automatic_ads.sort_by_key(|ad| ad.posted_at);
    let wait = settings.wait_minutes * seconds(MINUTE);
    for ad in automatic_ads {
        let next_turn = last_post_at.map_or(ready_at, |posted_at| posted_at + wait);
        let post_at = find_open_time(settings, next_turn.max(ready_at));
        planned_posts.push(PlannedPost {
            ad_id: ad.id,
            post_at,
        });
        last_post_at = Some(post_at);
    }

    planned_posts
}

pub fn count_posts_per_day(wait_minutes: i64, start_hour: i64, end_hour: i64) -> i64 {
    let open_minutes = (end_hour - start_hour).min(HOURS_PER_DAY) * seconds(HOUR) / seconds(MINUTE);

    open_minutes / wait_minutes
}

#[cfg(test)]
#[path = "tests/my_ads_schedule.rs"]
mod tests;
