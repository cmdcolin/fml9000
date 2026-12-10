use axum::extract::Path;
use axum::http::StatusCode;
use axum::Json;
use fml9000_core::get_distinct_albums;

use super::sources::{list, Items};
use crate::source::Source;

#[derive(serde_derive::Serialize)]
pub struct AlbumJson {
    artist: String,
    album: String,
    representative_filename: String,
}

pub async fn get_albums() -> Result<Json<Vec<AlbumJson>>, (StatusCode, String)> {
    let albums = tokio::task::spawn_blocking(get_distinct_albums)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    let json: Vec<AlbumJson> = albums
        .iter()
        .map(|t| AlbumJson {
            artist: t
                .album_artist
                .clone()
                .unwrap_or_else(|| t.artist.clone().unwrap_or_else(|| "Unknown".into())),
            album: t.album.clone().unwrap_or_else(|| "Unknown".into()),
            representative_filename: t.filename.clone(),
        })
        .collect();

    Ok(Json(json))
}

pub async fn get_album_tracks(Path((artist, album)): Path<(String, String)>) -> Items {
    list(Source::Album { artist, album }).await
}
