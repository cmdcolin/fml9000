pub mod browse;
pub mod log;
pub mod playback;
pub mod playlists;
pub mod queue;
pub mod radio;
pub mod shelf;
pub mod sidebar;
pub mod sources;
pub mod thumbnails;
pub mod youtube;

use axum::http::StatusCode;
use axum::Json;
use std::sync::Arc;

use crate::state::AppState;

pub type Reply = Result<Json<serde_json::Value>, (StatusCode, String)>;

pub async fn act(
    state: Arc<AppState>,
    action: impl FnOnce(&AppState) -> Result<(), String> + Send + 'static,
) -> Reply {
    tokio::task::spawn_blocking(move || {
        let result = action(&state);
        state.broadcast_state();
        result
    })
    .await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;

    Ok(Json(serde_json::json!({"ok": true})))
}
