use chrono::NaiveDateTime;
use fml9000_core::{MediaItem, Track, YouTubeVideo};
use rand::seq::IndexedRandom;
use std::collections::{HashMap, HashSet};
use std::hash::Hash;
use std::path::Path;
use std::sync::Arc;

use crate::taste::{explain, Taste};
use crate::wall::WallCache;

const MIN_SECS: i32 = 40;
const ATTEMPTS: usize = 40;
const VIDEO_SHARE: f64 = 0.25;
const OLD_FRIEND_DAYS: i64 = 90;
const SAMPLE_AT: f64 = 0.35;
pub const SAMPLE_SECS: f64 = 30.0;

#[derive(Clone, Copy, Default, PartialEq, serde_derive::Serialize, serde_derive::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Walls {
    No,
    #[default]
    Any,
    Only,
}

#[derive(Clone, Copy, Default, PartialEq, serde_derive::Serialize, serde_derive::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Pool {
    #[default]
    New,
    Any,
    Old,
    Keeps,
}

#[derive(Clone, serde_derive::Serialize)]
#[serde(untagged)]
pub enum Dig {
    Artist {
        name: String,
    },
    Channel {
        #[serde(skip)]
        id: i32,
        name: String,
    },
}

#[derive(Clone, Default, serde_derive::Serialize)]
pub struct Radio {
    pub on: bool,
    pub tuning: bool,
    pub walls: Walls,
    pub pool: Pool,
    pub digging: Option<Dig>,
    pub filename: Option<String>,
    pub video_id: Option<String>,
    pub is_wall: Option<bool>,
    pub why: Option<String>,
    pub sampling: bool,
    pub next: Option<UpNext>,
}

#[derive(Clone, serde_derive::Serialize)]
pub struct UpNext {
    #[serde(skip)]
    pub item: MediaItem,
    pub title: String,
    pub artist: String,
    pub why: String,
    pub f: Option<String>,
    pub video_id: Option<String>,
}

impl UpNext {
    pub fn of(pick: Pick, channel_names: &HashMap<i32, String>) -> Self {
        UpNext {
            title: pick.item.title().to_string(),
            artist: pick.item.artist_with_channel_names(channel_names),
            why: pick.why,
            f: pick.item.track_filename().map(str::to_string),
            video_id: pick.item.youtube_video_id().map(str::to_string),
            item: pick.item,
        }
    }
}

pub fn same(a: &MediaItem, b: &MediaItem) -> bool {
    a.track_filename() == b.track_filename() && a.video_db_id() == b.video_db_id()
}

#[derive(Default)]
pub struct Keeps {
    pub tracks: HashSet<String>,
    pub videos: HashSet<i32>,
}

impl Keeps {
    pub fn of(items: &[MediaItem]) -> Self {
        let mut keeps = Keeps::default();
        for item in items {
            match item {
                MediaItem::Track(track) => keeps.tracks.insert(track.filename.clone()),
                MediaItem::Video(video) => keeps.videos.insert(video.id),
            };
        }
        keeps
    }

    pub fn contains(&self, item: &MediaItem) -> bool {
        match item {
            MediaItem::Track(track) => self.tracks.contains(&track.filename),
            MediaItem::Video(video) => self.videos.contains(&video.id),
        }
    }
}

pub fn sample_start(duration_secs: f64) -> f64 {
    (duration_secs * SAMPLE_AT)
        .min(duration_secs - SAMPLE_SECS)
        .max(0.0)
}

pub struct Pick {
    pub item: MediaItem,
    pub why: String,
}

pub struct Tuning<'a> {
    pub walls: Walls,
    pub pool: Pool,
    pub digging: Option<&'a Dig>,
    pub cache: &'a WallCache,
    pub taste: &'a Taste,
    pub keeps: &'a Keeps,
    pub now: NaiveDateTime,
}

trait Heard {
    fn last_played(&self) -> Option<NaiveDateTime>;
}

impl Heard for Track {
    fn last_played(&self) -> Option<NaiveDateTime> {
        self.last_played
    }
}

impl Heard for YouTubeVideo {
    fn last_played(&self) -> Option<NaiveDateTime> {
        self.last_played
    }
}

type Tier<T> = Box<dyn Fn(&T) -> bool>;

fn tiers<T: Heard>(pool: Pool, now: NaiveDateTime) -> Vec<Tier<T>> {
    let long_ago = now - chrono::Duration::days(OLD_FRIEND_DAYS);
    match pool {
        Pool::New => vec![Box::new(|t: &T| t.last_played().is_none())],
        Pool::Any | Pool::Keeps => Vec::new(),
        Pool::Old => vec![
            Box::new(move |t: &T| t.last_played().is_some_and(|p| p < long_ago)),
            Box::new(|t: &T| t.last_played().is_some()),
        ],
    }
}

fn choose<'a, T: Heard, K: Hash + Eq>(
    eligible: Vec<&'a Arc<T>>,
    tiers: &[Tier<T>],
    group: impl Fn(&'a T) -> K,
    weight: impl Fn(&K) -> f64,
    playable: impl Fn(&T) -> bool,
) -> Option<Arc<T>> {
    let pool = tiers
        .iter()
        .map(|tier| eligible.iter().copied().filter(|i| tier(i)).collect::<Vec<_>>())
        .find(|pool| !pool.is_empty())
        .unwrap_or_else(|| eligible.clone());

    let mut groups: HashMap<K, Vec<&Arc<T>>> = HashMap::new();
    for item in pool {
        groups.entry(group(item)).or_default().push(item);
    }
    let groups: Vec<(K, Vec<&Arc<T>>)> = groups.into_iter().collect();

    std::iter::repeat_with(|| {
        groups
            .choose_weighted(&mut rand::rng(), |(key, _)| weight(key))
            .ok()?
            .1
            .choose(&mut rand::rng())
            .copied()
    })
    .take(ATTEMPTS)
    .flatten()
    .find(|i| playable(i))
    .cloned()
}

fn artist_of(track: &Track) -> &str {
    track.artist.as_deref().unwrap_or(&track.filename)
}

fn pick_track(tracks: &[Arc<Track>], artist: Option<&str>, tuning: &Tuning) -> Option<Pick> {
    let Tuning {
        walls,
        cache,
        taste,
        keeps,
        ..
    } = *tuning;
    let eligible = tracks
        .iter()
        .filter(|t| match artist {
            Some(name) => t.artist.as_deref() == Some(name),
            None => {
                (tuning.pool != Pool::Keeps || keeps.tracks.contains(&t.filename))
                    && t.duration_seconds.unwrap_or(0) >= MIN_SECS
                    && !taste.benched_track(&t.filename)
                    && (walls != Walls::Only || cache.known(&t.filename) == Some(true))
            }
        })
        .collect();

    let pool = if artist.is_some() { Pool::Any } else { tuning.pool };
    choose(
        eligible,
        &tiers(pool, tuning.now),
        artist_of,
        |name| taste.artist(name).weight(),
        |t| {
            Path::new(&t.filename).exists()
                && (artist.is_some()
                    || walls != Walls::No
                    || cache.check(&t.filename, t.duration_seconds.unwrap_or(0)) != Some(true))
        },
    )
    .map(|track| {
        let who = artist_of(&track).to_string();
        Pick {
            why: match artist {
                Some(name) => format!("Digging deeper into {name}"),
                None if tuning.pool == Pool::Keeps => "One of your keeps".to_string(),
                None => explain(&who, taste.artist(&who), track.last_played, tuning.now),
            },
            item: MediaItem::Track(track),
        }
    })
}

fn pick_video(
    videos: &[Arc<YouTubeVideo>],
    channel: Option<&str>,
    channel_id: Option<i32>,
    channel_names: &HashMap<i32, String>,
    tuning: &Tuning,
) -> Option<Pick> {
    let taste = tuning.taste;
    let eligible = videos
        .iter()
        .filter(|v| match channel_id {
            Some(id) => v.channel_id == id,
            None => {
                (tuning.pool != Pool::Keeps || tuning.keeps.videos.contains(&v.id))
                    && v.duration_seconds.is_none_or(|secs| secs >= MIN_SECS)
                    && !taste.benched_video(v.id)
            }
        })
        .collect();

    let pool = if channel_id.is_some() { Pool::Any } else { tuning.pool };
    choose(
        eligible,
        &tiers(pool, tuning.now),
        |v| v.channel_id,
        |id| taste.channel(*id).weight(),
        |_| true,
    )
    .map(|video| {
        let who = channel_names
            .get(&video.channel_id)
            .map_or("this channel", String::as_str);
        Pick {
            why: match channel {
                Some(name) => format!("Digging deeper into {name}"),
                None if tuning.pool == Pool::Keeps => "One of your keeps".to_string(),
                None => explain(who, taste.channel(video.channel_id), video.last_played, tuning.now),
            },
            item: MediaItem::Video(video),
        }
    })
}

pub fn pick(
    tracks: &[Arc<Track>],
    videos: &[Arc<YouTubeVideo>],
    channel_names: &HashMap<i32, String>,
    tuning: &Tuning,
) -> Option<Pick> {
    let track = || pick_track(tracks, None, tuning);
    let video = || pick_video(videos, None, None, channel_names, tuning);
    match tuning.digging {
        Some(Dig::Artist { name }) => pick_track(tracks, Some(name), tuning),
        Some(Dig::Channel { id, name }) => {
            pick_video(videos, Some(name), Some(*id), channel_names, tuning)
        }
        None if tuning.walls != Walls::Any => track(),
        None if rand::random_bool(VIDEO_SHARE) => video().or_else(track),
        None => track().or_else(video),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn samples_from_a_third_of_the_way_in_but_never_past_the_end() {
        assert_eq!(sample_start(300.0), 105.0);
        assert_eq!(sample_start(60.0), 21.0);
        assert_eq!(sample_start(40.0), 10.0);
        assert_eq!(sample_start(20.0), 0.0);
        assert_eq!(sample_start(0.0), 0.0);
    }
}
