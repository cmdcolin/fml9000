use fml9000_core::{MediaItem, Track, YouTubeVideo};
use rand::seq::IndexedRandom;
use std::collections::HashMap;
use std::hash::Hash;
use std::path::Path;
use std::sync::Arc;

use crate::wall::WallCache;

const MIN_SECS: i32 = 40;
const ATTEMPTS: usize = 40;
const VIDEO_SHARE: f64 = 0.25;

#[derive(Clone, Copy, Default, PartialEq, serde_derive::Serialize, serde_derive::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Walls {
    No,
    #[default]
    Any,
    Only,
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
    pub digging: Option<Dig>,
    pub filename: Option<String>,
    pub video_id: Option<String>,
    pub is_wall: Option<bool>,
    pub kept: bool,
}

fn choose<'a, T, K: Hash + Eq>(
    eligible: Vec<&'a Arc<T>>,
    unheard: impl Fn(&T) -> bool,
    group: impl Fn(&'a T) -> K,
    playable: impl Fn(&T) -> bool,
) -> Option<Arc<T>> {
    let fresh: Vec<&Arc<T>> = eligible.iter().copied().filter(|i| unheard(i)).collect();
    let pool = if fresh.is_empty() { eligible } else { fresh };

    let mut groups: HashMap<K, Vec<&Arc<T>>> = HashMap::new();
    for item in pool {
        groups.entry(group(item)).or_default().push(item);
    }
    let groups: Vec<Vec<&Arc<T>>> = groups.into_values().collect();

    std::iter::repeat_with(|| groups.choose(&mut rand::rng())?.choose(&mut rand::rng()).copied())
        .take(ATTEMPTS)
        .flatten()
        .find(|i| playable(i))
        .cloned()
}

fn pick_track(
    tracks: &[Arc<Track>],
    walls: Walls,
    artist: Option<&str>,
    cache: &WallCache,
) -> Option<MediaItem> {
    let eligible = tracks
        .iter()
        .filter(|t| match artist {
            Some(name) => t.artist.as_deref() == Some(name),
            None => {
                t.duration_seconds.unwrap_or(0) >= MIN_SECS
                    && (walls != Walls::Only || cache.known(&t.filename) == Some(true))
            }
        })
        .collect();

    choose(
        eligible,
        |t| t.last_played.is_none(),
        |t| t.artist.as_deref().unwrap_or(&t.filename),
        |t| {
            Path::new(&t.filename).exists()
                && (artist.is_some()
                    || walls != Walls::No
                    || cache.check(&t.filename, t.duration_seconds.unwrap_or(0)) != Some(true))
        },
    )
    .map(MediaItem::Track)
}

fn pick_video(videos: &[Arc<YouTubeVideo>], channel: Option<i32>) -> Option<MediaItem> {
    let eligible = videos
        .iter()
        .filter(|v| match channel {
            Some(id) => v.channel_id == id,
            None => v.duration_seconds.is_none_or(|secs| secs >= MIN_SECS),
        })
        .collect();

    choose(eligible, |v| v.last_played.is_none(), |v| v.channel_id, |_| true).map(MediaItem::Video)
}

pub fn pick(
    tracks: &[Arc<Track>],
    videos: &[Arc<YouTubeVideo>],
    walls: Walls,
    digging: Option<&Dig>,
    cache: &WallCache,
) -> Option<MediaItem> {
    let track = || pick_track(tracks, walls, None, cache);
    let video = || pick_video(videos, None);
    match digging {
        Some(Dig::Artist { name }) => pick_track(tracks, walls, Some(name), cache),
        Some(Dig::Channel { id, .. }) => pick_video(videos, Some(*id)),
        None if walls != Walls::Any => track(),
        None if rand::random_bool(VIDEO_SHARE) => video().or_else(track),
        None => track().or_else(video),
    }
}
