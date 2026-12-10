use chrono::{Duration, NaiveDateTime, Utc};
use fml9000_core::{get_all_videos, get_channel_name_map, YouTubeVideo};
use std::path::PathBuf;

const NEW_FOR_DAYS: i64 = 60;

#[derive(serde_derive::Serialize)]
pub struct Tape {
    id: i32,
    video_id: String,
    title: String,
    channel: String,
}

fn cleared_path() -> Option<PathBuf> {
    fml9000_core::settings::get_project_dirs().map(|dirs| dirs.config_dir().join("shelf-cleared"))
}

fn cleared_up_to() -> i32 {
    cleared_path()
        .and_then(|path| std::fs::read_to_string(path).ok())
        .and_then(|text| text.trim().parse().ok())
        .unwrap_or(0)
}

fn is_new(video: &YouTubeVideo, cleared: i32, since: NaiveDateTime) -> bool {
    video.id > cleared
        && video.last_played.is_none()
        && video.published_at.is_some_and(|published| published >= since)
}

pub fn new_tapes() -> Result<Vec<Tape>, String> {
    let cleared = cleared_up_to();
    let since = Utc::now().naive_utc() - Duration::days(NEW_FOR_DAYS);
    let channels = get_channel_name_map();
    let mut videos = get_all_videos()?;
    videos.retain(|v| is_new(v, cleared, since));
    videos.sort_by(|a, b| b.published_at.cmp(&a.published_at));

    Ok(videos
        .iter()
        .map(|v| Tape {
            id: v.id,
            video_id: v.video_id.clone(),
            title: v.title.clone(),
            channel: channels.get(&v.channel_id).cloned().unwrap_or_default(),
        })
        .collect())
}

pub fn clear(up_to: i32) -> Result<(), String> {
    let path = cleared_path().ok_or("No config directory")?;
    std::fs::write(path, up_to.max(cleared_up_to()).to_string())
        .map_err(|e| format!("Failed to clear the shelf: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(day: u32) -> NaiveDateTime {
        chrono::NaiveDate::from_ymd_opt(2026, 6, day)
            .unwrap()
            .and_hms_opt(0, 0, 0)
            .unwrap()
    }

    fn video(published_at: Option<NaiveDateTime>, last_played: Option<NaiveDateTime>) -> YouTubeVideo {
        YouTubeVideo {
            id: 10,
            video_id: "abc".to_string(),
            channel_id: 1,
            title: "Tape".to_string(),
            duration_seconds: None,
            thumbnail_url: None,
            published_at,
            fetched_at: at(20),
            play_count: 0,
            last_played,
            added: None,
        }
    }

    #[test]
    fn recent_unplayed_video_is_new() {
        assert!(is_new(&video(Some(at(15)), None), 9, at(1)));
    }

    #[test]
    fn cleared_played_old_or_undated_videos_are_not_new() {
        assert!(!is_new(&video(Some(at(15)), None), 10, at(1)));
        assert!(!is_new(&video(Some(at(15)), Some(at(16))), 9, at(1)));
        assert!(!is_new(&video(Some(at(15)), None), 9, at(17)));
        assert!(!is_new(&video(None, None), 9, at(1)));
    }
}
