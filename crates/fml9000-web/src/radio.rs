use fml9000_core::Track;
use rand::seq::IndexedRandom;
use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;

use crate::wall::WallCache;

const MIN_TRACK_SECS: i32 = 40;
const ATTEMPTS: usize = 40;

#[derive(Clone, Copy, Default, PartialEq, serde_derive::Serialize, serde_derive::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Walls {
    No,
    #[default]
    Any,
    Only,
}

#[derive(Clone, Default, serde_derive::Serialize)]
pub struct Radio {
    pub on: bool,
    pub walls: Walls,
    pub digging: Option<String>,
    pub filename: Option<String>,
    pub is_wall: Option<bool>,
    pub kept: bool,
}

pub fn pick(
    tracks: &[Arc<Track>],
    walls: Walls,
    digging: Option<&str>,
    cache: &WallCache,
) -> Option<Arc<Track>> {
    let eligible: Vec<&Arc<Track>> = tracks
        .iter()
        .filter(|t| match digging {
            Some(artist) => t.artist.as_deref() == Some(artist),
            None => {
                t.duration_seconds.unwrap_or(0) >= MIN_TRACK_SECS
                    && (walls != Walls::Only || cache.known(&t.filename) == Some(true))
            }
        })
        .collect();
    let unheard: Vec<&Arc<Track>> = eligible
        .iter()
        .copied()
        .filter(|t| t.last_played.is_none())
        .collect();
    let pool = if unheard.is_empty() { eligible } else { unheard };

    let mut by_artist: HashMap<&str, Vec<&Arc<Track>>> = HashMap::new();
    for track in pool {
        by_artist
            .entry(track.artist.as_deref().unwrap_or(&track.filename))
            .or_default()
            .push(track);
    }
    let artists: Vec<Vec<&Arc<Track>>> = by_artist.into_values().collect();
    let mut rng = rand::rng();

    std::iter::repeat_with(|| artists.choose(&mut rng)?.choose(&mut rand::rng()).copied())
        .take(ATTEMPTS)
        .flatten()
        .find(|t| {
            Path::new(&t.filename).exists()
                && (digging.is_some()
                    || walls != Walls::No
                    || cache.check(&t.filename, t.duration_seconds.unwrap_or(0)) != Some(true))
        })
        .cloned()
}
