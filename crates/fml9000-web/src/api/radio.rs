use axum::extract::State;
use axum::Json;
use std::sync::Arc;

use super::{act, Reply};
use crate::radio::{Pool, Walls};
use crate::source::ItemKey;
use crate::state::AppState;

pub async fn next(State(state): State<Arc<AppState>>) -> Reply {
    act(state, AppState::radio_next).await
}

pub async fn play(State(state): State<Arc<AppState>>, Json(key): Json<ItemKey>) -> Reply {
    act(state, move |s| s.radio_play(&key)).await
}

#[derive(serde_derive::Deserialize)]
pub struct PoolRequest {
    pub pool: Pool,
}

pub async fn pool(State(state): State<Arc<AppState>>, Json(req): Json<PoolRequest>) -> Reply {
    act(state, move |s| s.radio_set_pool(req.pool)).await
}

#[derive(serde_derive::Deserialize)]
pub struct WallsRequest {
    pub walls: Walls,
}

pub async fn walls(State(state): State<Arc<AppState>>, Json(req): Json<WallsRequest>) -> Reply {
    act(state, move |s| s.radio_set_walls(req.walls)).await
}

pub async fn keep(State(state): State<Arc<AppState>>, Json(key): Json<ItemKey>) -> Reply {
    act(state, move |s| s.radio_keep(&key)).await
}

pub async fn dig(State(state): State<Arc<AppState>>) -> Reply {
    act(state, AppState::radio_toggle_dig).await
}

pub async fn veto(State(state): State<Arc<AppState>>) -> Reply {
    act(state, AppState::radio_veto).await
}

#[derive(serde_derive::Deserialize)]
pub struct SampleRequest {
    pub on: bool,
}

pub async fn sample(State(state): State<Arc<AppState>>, Json(req): Json<SampleRequest>) -> Reply {
    act(state, move |s| s.radio_set_sampling(req.on)).await
}

pub async fn let_play(State(state): State<Arc<AppState>>) -> Reply {
    act(state, |s| {
        s.radio_let_play();
        Ok(())
    })
    .await
}
