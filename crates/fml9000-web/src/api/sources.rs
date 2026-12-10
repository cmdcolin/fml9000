use axum::extract::Path;
use axum::http::StatusCode;
use axum::Json;
use fml9000_core::MediaItem;

use crate::source::Source;

#[derive(serde_derive::Serialize)]
pub struct MediaItemJson {
    pub kind: String,
    pub f: Option<String>,
    pub video_id: Option<String>,
    pub video_db_id: Option<i32>,
    pub t: Option<String>,
    pub ar: Option<String>,
    pub al: Option<String>,
    pub aa: Option<String>,
    pub tr: Option<String>,
    pub g: Option<String>,
    pub d: Option<i32>,
    pub pc: i32,
    pub lp: Option<String>,
    pub ad: Option<String>,
}

fn media_item_to_json(item: &MediaItem) -> MediaItemJson {
    let (aa, tr, g) = match item {
        MediaItem::Track(t) => (t.album_artist.clone(), t.track.clone(), t.genre.clone()),
        MediaItem::Video(_) => (None, None, None),
    };
    MediaItemJson {
        kind: match item {
            MediaItem::Track(_) => "track".into(),
            MediaItem::Video(_) => "video".into(),
        },
        f: item.track_filename().map(str::to_string),
        video_id: item.youtube_video_id().map(str::to_string),
        video_db_id: item.video_db_id(),
        t: Some(item.title().to_string()),
        ar: Some(item.artist().to_string()),
        al: Some(item.album().to_string()),
        aa,
        tr,
        g,
        d: item.duration_seconds(),
        pc: item.play_count(),
        lp: item.last_played().map(|d| d.format("%Y-%m-%d").to_string()),
        ad: item.added().map(|d| d.format("%Y-%m-%d").to_string()),
    }
}

pub type Items = Result<Json<Vec<MediaItemJson>>, (StatusCode, String)>;

pub async fn list(source: Source) -> Items {
    let items = tokio::task::spawn_blocking(move || source.load())
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;
    Ok(Json(items.iter().map(media_item_to_json).collect()))
}

pub async fn get_source_items(Path(id): Path<String>) -> Items {
    list(Source::Auto { id }).await
}
