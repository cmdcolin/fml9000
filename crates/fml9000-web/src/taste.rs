use chrono::NaiveDateTime;
use fml9000_core::Listen;
use std::collections::{HashMap, HashSet};

const HALF_LIFE_DAYS: f64 = 90.0;
const EARLY_SKIP_SECS: f64 = 30.0;
const HEARD_OUT: f64 = 0.8;
const BENCHED_DAYS: i64 = 60;
const MAX_LEAN: f64 = 3.0;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Ending {
    Finished,
    Skipped,
    Stopped,
    Sampled,
    Vetoed,
}

impl Ending {
    pub fn as_str(self) -> &'static str {
        match self {
            Ending::Finished => "finished",
            Ending::Skipped => "skipped",
            Ending::Stopped => "stopped",
            Ending::Sampled => "sampled",
            Ending::Vetoed => "vetoed",
        }
    }
}

#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct Score {
    pub heard_out: u32,
    pub kept: u32,
    pub skipped_early: u32,
    pub lean: f64,
}

impl Score {
    pub fn weight(&self) -> f64 {
        2f64.powf(self.lean.clamp(-MAX_LEAN, MAX_LEAN))
    }
}

#[derive(Default)]
pub struct Taste {
    artists: HashMap<String, Score>,
    channels: HashMap<i32, Score>,
    benched_tracks: HashSet<String>,
    benched_videos: HashSet<i32>,
}

fn heard_out(listen: &Listen) -> bool {
    listen.ending == Ending::Finished.as_str()
        || listen
            .duration_secs
            .is_some_and(|d| d > 0.0 && listen.heard_secs >= d * HEARD_OUT)
}

fn skipped_early(listen: &Listen) -> bool {
    listen.ending == Ending::Skipped.as_str() && listen.heard_secs < EARLY_SKIP_SECS
}

fn vetoed(listen: &Listen) -> bool {
    listen.ending == Ending::Vetoed.as_str()
}

fn signal(listen: &Listen) -> f64 {
    let kept = if listen.kept { 2.0 } else { 0.0 };
    let heard = if heard_out(listen) {
        1.0
    } else if skipped_early(listen) {
        -1.0
    } else if vetoed(listen) {
        -0.5
    } else if listen.ending == Ending::Skipped.as_str() {
        -0.25
    } else {
        0.0
    };
    kept + heard
}

fn add(score: &mut Score, listen: &Listen, decay: f64) {
    score.heard_out += u32::from(heard_out(listen));
    score.kept += u32::from(listen.kept);
    score.skipped_early += u32::from(skipped_early(listen));
    score.lean += signal(listen) * decay;
}

impl Taste {
    pub fn learn(listens: &[Listen], now: NaiveDateTime) -> Self {
        let mut taste = Taste::default();
        for listen in listens {
            let age_days = (now - listen.started_at).num_seconds() as f64 / 86_400.0;
            let decay = 0.5f64.powf(age_days.max(0.0) / HALF_LIFE_DAYS);
            let score = match listen.channel_id {
                Some(id) => taste.channels.entry(id).or_default(),
                None => taste.artists.entry(listen.artist.clone()).or_default(),
            };
            add(score, listen, decay);

            if (skipped_early(listen) || vetoed(listen))
                && !listen.kept
                && (now - listen.started_at).num_days() < BENCHED_DAYS
            {
                if let Some(filename) = &listen.track_filename {
                    taste.benched_tracks.insert(filename.clone());
                }
                if let Some(id) = listen.youtube_video_id {
                    taste.benched_videos.insert(id);
                }
            }
        }
        taste
    }

    pub fn artist(&self, name: &str) -> Score {
        self.artists.get(name).copied().unwrap_or_default()
    }

    pub fn channel(&self, id: i32) -> Score {
        self.channels.get(&id).copied().unwrap_or_default()
    }

    pub fn benched_track(&self, filename: &str) -> bool {
        self.benched_tracks.contains(filename)
    }

    pub fn benched_video(&self, id: i32) -> bool {
        self.benched_videos.contains(&id)
    }
}

pub fn ago(then: NaiveDateTime, now: NaiveDateTime) -> String {
    let days = (now - then).num_days();
    match days {
        0 => "today".to_string(),
        1 => "yesterday".to_string(),
        2..=13 => format!("{days} days ago"),
        14..=60 => format!("{} weeks ago", days / 7),
        61..=729 => format!("{} months ago", days / 30),
        _ => format!("{} years ago", days / 365),
    }
}

pub fn explain(
    who: &str,
    score: Score,
    last_played: Option<NaiveDateTime>,
    now: NaiveDateTime,
) -> String {
    match last_played {
        None if score.kept > 0 => format!("New to you, and you've kept {} by {who}", score.kept),
        None if score.heard_out > 0 => format!("New to you, from {who}, who you play to the end"),
        None if score == Score::default() => format!("First time hearing {who}"),
        None => "Never on air before".to_string(),
        Some(_) if score.kept > 0 => format!("You've kept {} by {who}", score.kept),
        Some(then) if (now - then).num_days() > 180 => {
            format!("Last heard {}", ago(then, now))
        }
        Some(_) if score.skipped_early > score.heard_out => {
            format!("Giving {who} another chance")
        }
        Some(then) => format!("Last heard {}", ago(then, now)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn day(n: u32) -> NaiveDateTime {
        chrono::NaiveDate::from_ymd_opt(2026, 1, 1)
            .unwrap()
            .and_hms_opt(0, 0, 0)
            .unwrap()
            + chrono::Duration::days(i64::from(n))
    }

    fn listen(artist: &str, at: u32, heard: f64, ending: Ending, kept: bool) -> Listen {
        Listen {
            id: 0,
            track_filename: Some(format!("/{artist}.mp3")),
            youtube_video_id: None,
            channel_id: None,
            title: "Song".to_string(),
            artist: artist.to_string(),
            started_at: day(at),
            heard_secs: heard,
            duration_secs: Some(200.0),
            ending: ending.as_str().to_string(),
            kept,
            on_radio: true,
        }
    }

    #[test]
    fn keeping_and_finishing_lean_toward_an_artist() {
        let taste = Taste::learn(
            &[
                listen("liked", 10, 200.0, Ending::Finished, true),
                listen("liked", 11, 190.0, Ending::Skipped, false),
            ],
            day(11),
        );
        let liked = taste.artist("liked");
        assert_eq!((liked.heard_out, liked.kept), (2, 1));
        assert!(liked.weight() > 4.0, "{liked:?}");
        assert_eq!(taste.artist("unknown").weight(), 1.0);
    }

    #[test]
    fn early_skips_lean_away_and_bench_the_track_for_a_while() {
        let listens = [listen("meh", 10, 5.0, Ending::Skipped, false)];
        let soon = Taste::learn(&listens, day(20));
        assert!(soon.artist("meh").weight() < 1.0);
        assert!(soon.benched_track("/meh.mp3"));
        assert!(!Taste::learn(&listens, day(100)).benched_track("/meh.mp3"));
    }

    #[test]
    fn old_listens_count_for_less() {
        let listens = [listen("old", 0, 200.0, Ending::Finished, false)];
        let fresh = Taste::learn(&listens, day(0)).artist("old").lean;
        let faded = Taste::learn(&listens, day(180)).artist("old").lean;
        assert!((fresh - 1.0).abs() < 1e-9);
        assert!((faded - 0.25).abs() < 1e-9);
    }

    #[test]
    fn a_sample_that_runs_out_says_nothing_but_a_kept_sample_counts() {
        let ran_out = Taste::learn(&[listen("x", 0, 30.0, Ending::Sampled, false)], day(0));
        assert_eq!(ran_out.artist("x").lean, 0.0);
        assert!(!ran_out.benched_track("/x.mp3"));
        let kept = Taste::learn(&[listen("y", 0, 12.0, Ending::Sampled, true)], day(0));
        assert_eq!(kept.artist("y").kept, 1);
        assert!(kept.artist("y").weight() > 1.0);
    }

    #[test]
    fn a_veto_leans_away_less_than_an_early_skip_and_benches_the_track() {
        let vetoed = Taste::learn(&[listen("v", 10, 0.0, Ending::Vetoed, false)], day(10));
        let skipped = Taste::learn(&[listen("s", 10, 5.0, Ending::Skipped, false)], day(10));
        assert!(vetoed.artist("v").weight() < 1.0);
        assert!(vetoed.artist("v").weight() > skipped.artist("s").weight());
        assert_eq!(vetoed.artist("v").skipped_early, 0);
        assert!(vetoed.benched_track("/v.mp3"));
    }

    #[test]
    fn a_kept_track_is_never_benched() {
        let taste = Taste::learn(&[listen("k", 10, 0.0, Ending::Vetoed, true)], day(10));
        assert!(!taste.benched_track("/k.mp3"));
    }

    #[test]
    fn stopping_says_nothing_about_taste() {
        let taste = Taste::learn(&[listen("x", 0, 10.0, Ending::Stopped, false)], day(0));
        assert_eq!(taste.artist("x").lean, 0.0);
    }

    #[test]
    fn explains_picks_in_plain_words() {
        let kept = Score {
            kept: 2,
            ..Score::default()
        };
        let skipped = Score {
            skipped_early: 1,
            ..Score::default()
        };
        assert_eq!(explain("Foo", Score::default(), None, day(0)), "First time hearing Foo");
        assert_eq!(explain("Foo", skipped, None, day(0)), "Never on air before");
        assert_eq!(explain("Foo", kept, Some(day(0)), day(1)), "You've kept 2 by Foo");
        assert_eq!(explain("Foo", Score::default(), Some(day(0)), day(400)), "Last heard 13 months ago");
    }
}
