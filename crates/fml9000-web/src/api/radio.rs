use axum::extract::State;
use axum::Json;
use std::sync::Arc;

use super::{act, Reply};
use crate::radio::Walls;
use crate::state::AppState;

pub async fn next(State(state): State<Arc<AppState>>) -> Reply {
    act(state, AppState::radio_next).await
}

#[derive(serde_derive::Deserialize)]
pub struct PlayRequest {
    pub id: i32,
}

pub async fn play(State(state): State<Arc<AppState>>, Json(req): Json<PlayRequest>) -> Reply {
    act(state, move |s| s.radio_play_video(req.id)).await
}

#[derive(serde_derive::Deserialize)]
pub struct WallsRequest {
    pub walls: Walls,
}

pub async fn walls(State(state): State<Arc<AppState>>, Json(req): Json<WallsRequest>) -> Reply {
    act(state, move |s| s.radio_set_walls(req.walls)).await
}

pub async fn keep(State(state): State<Arc<AppState>>) -> Reply {
    act(state, AppState::radio_keep).await
}

pub async fn dig(State(state): State<Arc<AppState>>) -> Reply {
    act(state, |s| {
        s.radio_toggle_dig();
        Ok(())
    })
    .await
}
