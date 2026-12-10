use chrono::{Duration, FixedOffset, NaiveDate, NaiveDateTime};
use fml9000_core::Listen;
use std::collections::{HashMap, HashSet};

const COUNTS_AS_LISTEN_SECS: f64 = 30.0;
const TOP: usize = 3;

#[derive(serde_derive::Serialize, Debug, PartialEq, Default)]
pub struct Week {
    pub listened_secs: f64,
    pub listens: usize,
    pub first_listens: usize,
    pub new_artists: Vec<String>,
    pub top_artists: Vec<String>,
    pub streak_days: u32,
}

fn counts(listen: &Listen) -> bool {
    listen.heard_secs >= COUNTS_AS_LISTEN_SECS || listen.kept
}

fn local_day(at: NaiveDateTime, offset: FixedOffset) -> NaiveDate {
    (at + offset).date()
}

fn streak(listens: &[Listen], now: NaiveDateTime, offset: FixedOffset) -> u32 {
    let days: HashSet<NaiveDate> = listens
        .iter()
        .filter(|l| counts(l))
        .map(|l| local_day(l.started_at, offset))
        .collect();
    let today = local_day(now, offset);
    let start = if days.contains(&today) {
        today
    } else {
        today - Duration::days(1)
    };
    (0..)
        .take_while(|back| days.contains(&(start - Duration::days(*back))))
        .count() as u32
}

pub fn week(listens: &[Listen], now: NaiveDateTime, offset: FixedOffset) -> Week {
    let since = now - Duration::days(7);
    let (before, this_week): (Vec<&Listen>, Vec<&Listen>) =
        listens.iter().partition(|l| l.started_at < since);
    let known: HashSet<&str> = before.iter().map(|l| l.artist.as_str()).collect();
    let heard: Vec<&Listen> = this_week.into_iter().filter(|l| counts(l)).collect();

    let mut new_artists: Vec<String> = Vec::new();
    for listen in &heard {
        if !known.contains(listen.artist.as_str()) && !new_artists.contains(&listen.artist) {
            new_artists.push(listen.artist.clone());
        }
    }

    let mut time_by_artist: HashMap<&str, f64> = HashMap::new();
    for listen in &heard {
        *time_by_artist.entry(listen.artist.as_str()).or_default() += listen.heard_secs;
    }
    let mut top: Vec<(&str, f64)> = time_by_artist.into_iter().collect();
    top.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(b.0)));

    Week {
        listened_secs: heard.iter().map(|l| l.heard_secs).sum(),
        listens: heard.len(),
        first_listens: new_artists.len(),
        new_artists: new_artists.into_iter().take(TOP).collect(),
        top_artists: top.into_iter().take(TOP).map(|(a, _)| a.to_string()).collect(),
        streak_days: streak(listens, now, offset),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(day: u32, hour: u32) -> NaiveDateTime {
        NaiveDate::from_ymd_opt(2026, 3, day)
            .unwrap()
            .and_hms_opt(hour, 0, 0)
            .unwrap()
    }

    fn listen(artist: &str, when: NaiveDateTime, heard: f64) -> Listen {
        Listen {
            id: 0,
            track_filename: None,
            youtube_video_id: None,
            channel_id: None,
            title: "Song".to_string(),
            artist: artist.to_string(),
            started_at: when,
            heard_secs: heard,
            duration_secs: None,
            ending: "finished".to_string(),
            kept: false,
            on_radio: true,
        }
    }

    fn utc() -> FixedOffset {
        FixedOffset::east_opt(0).unwrap()
    }

    #[test]
    fn sums_the_week_and_ignores_brief_skips() {
        let listens = [
            listen("old", at(1, 12), 300.0),
            listen("old", at(19, 12), 200.0),
            listen("new", at(20, 12), 100.0),
            listen("new", at(20, 13), 5.0),
        ];
        let week = week(&listens, at(20, 20), utc());
        assert_eq!(week.listened_secs, 300.0);
        assert_eq!(week.listens, 2);
        assert_eq!(week.new_artists, ["new"]);
        assert_eq!(week.top_artists, ["old", "new"]);
    }

    #[test]
    fn a_streak_counts_back_from_today_or_yesterday() {
        let listens = [
            listen("a", at(17, 12), 60.0),
            listen("a", at(18, 12), 60.0),
            listen("a", at(19, 12), 60.0),
        ];
        assert_eq!(streak(&listens, at(19, 20), utc()), 3);
        assert_eq!(streak(&listens, at(20, 9), utc()), 3);
        assert_eq!(streak(&listens, at(21, 9), utc()), 0);
    }

    #[test]
    fn days_follow_local_time() {
        let late_evening_in_new_york = at(18, 3);
        let listens = [listen("a", late_evening_in_new_york, 60.0)];
        let new_york = FixedOffset::west_opt(5 * 3600).unwrap();
        assert_eq!(streak(&listens, at(18, 20), new_york), 1);
        assert_eq!(streak(&listens, at(18, 20), utc()), 1);
        assert_eq!(streak(&listens, at(19, 20), utc()), 1);
        assert_eq!(streak(&listens, at(19, 20), new_york), 0);
    }
}
