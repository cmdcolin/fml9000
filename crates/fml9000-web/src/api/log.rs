use axum::http::StatusCode;
use axum::Json;
use fml9000_core::{load_listens, load_video_by_id, Listen};

use crate::log::{self, Week};
use crate::taste::Ending;

const RECENT: usize = 24;

#[derive(serde_derive::Serialize)]
pub struct Entry {
    title: String,
    artist: String,
    f: Option<String>,
    video_db_id: Option<i32>,
    video_id: Option<String>,
    started_at: String,
    heard_secs: f64,
    duration_secs: Option<f64>,
    ending: String,
    kept: bool,
    on_radio: bool,
}

#[derive(serde_derive::Serialize)]
pub struct LogJson {
    recent: Vec<Entry>,
    week: Week,
}

fn entry(listen: &Listen) -> Entry {
    Entry {
        title: listen.title.clone(),
        artist: listen.artist.clone(),
        f: listen.track_filename.clone(),
        video_db_id: listen.youtube_video_id,
        video_id: listen
            .youtube_video_id
            .and_then(load_video_by_id)
            .map(|v| v.video_id.clone()),
        started_at: listen.started_at.and_utc().to_rfc3339(),
        heard_secs: listen.heard_secs,
        duration_secs: listen.duration_secs,
        ending: listen.ending.clone(),
        kept: listen.kept,
        on_radio: listen.on_radio,
    }
}

pub async fn get_log() -> Result<Json<LogJson>, (StatusCode, String)> {
    tokio::task::spawn_blocking(|| {
        let listens: Vec<Listen> = load_listens()?
            .into_iter()
            .filter(|l| l.ending != Ending::Vetoed.as_str())
            .collect();
        let now = chrono::Utc::now().naive_utc();
        let offset = *chrono::Local::now().offset();
        Ok(LogJson {
            recent: listens.iter().rev().take(RECENT).map(entry).collect(),
            week: log::week(&listens, now, offset),
        })
    })
    .await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
    .map(Json)
    .map_err(|e: String| (StatusCode::INTERNAL_SERVER_ERROR, e))
}
