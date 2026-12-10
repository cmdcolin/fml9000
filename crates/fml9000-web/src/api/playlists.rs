use axum::extract::Path;
use axum::http::StatusCode;
use axum::Json;
use fml9000_core::{
    add_to_playlist, create_playlist, delete_playlist, get_user_playlists, remove_from_playlist,
    rename_playlist, MediaItem,
};

use super::sources::{self, Items};
use crate::source::{ItemKey, Source};

#[derive(serde_derive::Serialize)]
pub struct PlaylistJson {
    id: i32,
    name: String,
    created_at: String,
}

pub async fn list(
) -> Result<Json<Vec<PlaylistJson>>, (StatusCode, String)> {
    let playlists = tokio::task::spawn_blocking(|| get_user_playlists())
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;

    Ok(Json(
        playlists
            .iter()
            .map(|p| PlaylistJson {
                id: p.id,
                name: p.name.clone(),
                created_at: p.created_at.format("%Y-%m-%d").to_string(),
            })
            .collect(),
    ))
}

#[derive(serde_derive::Deserialize)]
pub struct CreateRequest {
    pub name: String,
}

pub async fn create(
    Json(req): Json<CreateRequest>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    let name = req.name;
    let id = tokio::task::spawn_blocking(move || create_playlist(&name))
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;

    Ok(Json(serde_json::json!({"ok": true, "id": id})))
}

pub async fn delete(
    Path(id): Path<i32>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    tokio::task::spawn_blocking(move || delete_playlist(id))
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;

    Ok(Json(serde_json::json!({"ok": true})))
}

#[derive(serde_derive::Deserialize)]
pub struct RenameRequest {
    pub name: String,
}

pub async fn rename(
    Path(id): Path<i32>,
    Json(req): Json<RenameRequest>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    let name = req.name;
    tokio::task::spawn_blocking(move || rename_playlist(id, &name))
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;

    Ok(Json(serde_json::json!({"ok": true})))
}

pub async fn get_items(Path(id): Path<i32>) -> Items {
    sources::list(Source::Playlist { id }).await
}

async fn change(
    id: i32,
    key: ItemKey,
    action: fn(i32, &MediaItem) -> Result<(), String>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    tokio::task::spawn_blocking(move || key.load().map_or(Ok(()), |item| action(id, &item)))
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;

    Ok(Json(serde_json::json!({"ok": true})))
}

pub async fn add_item(
    Path(id): Path<i32>,
    Json(key): Json<ItemKey>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    change(id, key, add_to_playlist).await
}

pub async fn remove_item(
    Path(id): Path<i32>,
    Json(key): Json<ItemKey>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    change(id, key, remove_from_playlist).await
}
