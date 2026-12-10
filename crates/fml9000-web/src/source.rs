use fml9000_core::{
    get_all_media, get_all_videos, get_playlist_items, get_queue_items, get_videos_for_channel,
    load_recently_added_items, load_recently_played_items, load_track_by_filename, load_tracks,
    load_tracks_by_album, load_video_by_id, MediaItem,
};

#[derive(Clone, serde_derive::Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum Source {
    Auto { id: String },
    Playlist { id: i32 },
    Channel { id: i32 },
    Album { artist: String, album: String },
}

impl Source {
    pub fn load(&self) -> Result<Vec<MediaItem>, String> {
        Ok(match self {
            Source::Auto { id } => match id.as_str() {
                "all-media" => get_all_media(),
                "all-tracks" => load_tracks()?.into_iter().map(MediaItem::Track).collect(),
                "all-videos" => get_all_videos()?.into_iter().map(MediaItem::Video).collect(),
                "recently-added" => load_recently_added_items(0),
                "recently-played" => load_recently_played_items(100),
                "queue" => get_queue_items(),
                _ => Vec::new(),
            },
            Source::Playlist { id } => get_playlist_items(*id)?,
            Source::Channel { id } => get_videos_for_channel(*id)?
                .into_iter()
                .map(MediaItem::Video)
                .collect(),
            Source::Album { artist, album } => load_tracks_by_album(artist, album)
                .into_iter()
                .map(MediaItem::Track)
                .collect(),
        })
    }
}

pub fn load_all(sources: &[Source]) -> Result<Vec<MediaItem>, String> {
    sources.iter().try_fold(Vec::new(), |mut items, source| {
        items.extend(source.load()?);
        Ok(items)
    })
}

#[derive(serde_derive::Deserialize)]
pub struct ItemKey {
    pub track_filename: Option<String>,
    pub youtube_video_id: Option<i32>,
}

impl ItemKey {
    pub fn load(&self) -> Option<MediaItem> {
        match (&self.track_filename, self.youtube_video_id) {
            (Some(filename), _) => load_track_by_filename(filename).map(MediaItem::Track),
            (None, Some(id)) => load_video_by_id(id).map(MediaItem::Video),
            (None, None) => None,
        }
    }

    pub fn matches(&self, item: &MediaItem) -> bool {
        match &self.track_filename {
            Some(filename) => item.track_filename() == Some(filename.as_str()),
            None => self.youtube_video_id.is_some() && item.video_db_id() == self.youtube_video_id,
        }
    }
}

pub fn arrange(items: Vec<MediaItem>, order: Option<&[usize]>) -> Vec<MediaItem> {
    match order {
        Some(order) => order.iter().filter_map(|&i| items.get(i).cloned()).collect(),
        None => items,
    }
}

pub fn find(items: &[MediaItem], key: &ItemKey, near: usize) -> Option<usize> {
    items
        .get(near)
        .is_some_and(|item| key.matches(item))
        .then_some(near)
        .or_else(|| items.iter().position(|item| key.matches(item)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use fml9000_core::Track;
    use std::sync::Arc;

    fn track(filename: &str) -> MediaItem {
        MediaItem::Track(Arc::new(Track {
            filename: filename.to_string(),
            title: None,
            artist: None,
            track: None,
            album: None,
            genre: None,
            album_artist: None,
            added: None,
            duration_seconds: None,
            play_count: 0,
            last_played: None,
        }))
    }

    fn key(filename: &str) -> ItemKey {
        ItemKey {
            track_filename: Some(filename.to_string()),
            youtube_video_id: None,
        }
    }

    fn names(items: &[MediaItem]) -> Vec<&str> {
        items.iter().filter_map(MediaItem::track_filename).collect()
    }

    #[test]
    fn arranges_items_in_the_order_the_listener_sees() {
        let items = vec![track("a"), track("b"), track("c")];
        assert_eq!(names(&arrange(items.clone(), Some(&[2, 0]))), ["c", "a"]);
        assert_eq!(names(&arrange(items, None)), ["a", "b", "c"]);
    }

    #[test]
    fn ignores_positions_past_the_end_of_a_shrunken_list() {
        assert_eq!(names(&arrange(vec![track("a")], Some(&[5, 0]))), ["a"]);
    }

    #[test]
    fn finds_the_requested_item_even_when_the_list_has_shifted() {
        let items = vec![track("new"), track("a"), track("b")];
        assert_eq!(find(&items, &key("a"), 1), Some(1));
        assert_eq!(find(&items, &key("b"), 1), Some(2));
        assert_eq!(find(&items, &key("gone"), 0), None);
    }

    #[test]
    fn an_empty_key_matches_nothing() {
        let empty = ItemKey {
            track_filename: None,
            youtube_video_id: None,
        };
        assert_eq!(find(&[track("a")], &empty, 0), None);
    }
}
