use axum::extract::State;
use axum::http::StatusCode;
use axum::Json;
use std::sync::Arc;

use crate::radio::Walls;
use crate::state::AppState;

type Reply = Result<Json<serde_json::Value>, (StatusCode, String)>;

async fn run(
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

pub async fn next(State(state): State<Arc<AppState>>) -> Reply {
    run(state, AppState::radio_next).await
}

#[derive(serde_derive::Deserialize)]
pub struct PlayRequest {
    pub id: i32,
}

pub async fn play(State(state): State<Arc<AppState>>, Json(req): Json<PlayRequest>) -> Reply {
    run(state, move |s| s.radio_play_video(req.id)).await
}

#[derive(serde_derive::Deserialize)]
pub struct WallsRequest {
    pub walls: Walls,
}

pub async fn walls(State(state): State<Arc<AppState>>, Json(req): Json<WallsRequest>) -> Reply {
    run(state, move |s| s.radio_set_walls(req.walls)).await
}

pub async fn keep(State(state): State<Arc<AppState>>) -> Reply {
    run(state, AppState::radio_keep).await
}

pub async fn dig(State(state): State<Arc<AppState>>) -> Reply {
    run(state, |s| {
        s.radio_toggle_dig();
        Ok(())
    })
    .await
}
