use axum::extract::State;
use axum::http::StatusCode;
use axum::Json;
use std::sync::atomic::Ordering;
use std::sync::Arc;

use super::{act, Reply};
use crate::source::{ItemKey, Source};
use crate::state::{AppState, AudioCommand, PlaybackState};

#[derive(serde_derive::Deserialize)]
pub struct PlayRequest {
    pub sources: Vec<Source>,
    pub order: Option<Vec<usize>>,
    pub index: usize,
    pub key: ItemKey,
}

#[derive(serde_derive::Deserialize)]
pub struct SeekRequest {
    pub position_secs: f64,
}

#[derive(serde_derive::Deserialize)]
pub struct VolumeRequest {
    pub volume: f32,
}

#[derive(serde_derive::Deserialize)]
pub struct ShuffleRequest {
    pub enabled: bool,
}

#[derive(serde_derive::Deserialize)]
pub struct RepeatRequest {
    pub mode: String,
}

pub async fn play(State(state): State<Arc<AppState>>, Json(req): Json<PlayRequest>) -> Reply {
    act(state, move |s| {
        s.play_from(&req.sources, req.order.as_deref(), req.index, &req.key)
    })
    .await
}

pub async fn pause(State(state): State<Arc<AppState>>) -> Reply {
    act(state, |s| {
        s.send_audio(AudioCommand::Pause);
        Ok(())
    })
    .await
}

pub async fn resume(State(state): State<Arc<AppState>>) -> Reply {
    act(state, |s| {
        s.send_audio(AudioCommand::Resume);
        Ok(())
    })
    .await
}

pub async fn stop(State(state): State<Arc<AppState>>) -> Reply {
    act(state, |s| {
        s.stop();
        Ok(())
    })
    .await
}

pub async fn next(State(state): State<Arc<AppState>>) -> Reply {
    act(state, AppState::play_next).await
}

pub async fn prev(State(state): State<Arc<AppState>>) -> Reply {
    act(state, AppState::play_prev).await
}

pub async fn seek(State(state): State<Arc<AppState>>, Json(req): Json<SeekRequest>) -> Reply {
    act(state, move |s| {
        s.send_audio(AudioCommand::Seek(req.position_secs));
        Ok(())
    })
    .await
}

pub async fn volume(State(state): State<Arc<AppState>>, Json(req): Json<VolumeRequest>) -> Reply {
    act(state, move |s| {
        s.send_audio(AudioCommand::SetVolume(req.volume));
        *s.volume.lock().unwrap() = req.volume;
        s.save_settings();
        Ok(())
    })
    .await
}

pub async fn set_shuffle(
    State(state): State<Arc<AppState>>,
    Json(req): Json<ShuffleRequest>,
) -> Reply {
    act(state, move |s| {
        s.shuffle_enabled.store(req.enabled, Ordering::Relaxed);
        s.save_settings();
        Ok(())
    })
    .await
}

pub async fn set_repeat(
    State(state): State<Arc<AppState>>,
    Json(req): Json<RepeatRequest>,
) -> Reply {
    let mode = match req.mode.as_str() {
        "off" => fml9000_core::RepeatMode::Off,
        "one" => fml9000_core::RepeatMode::One,
        _ => fml9000_core::RepeatMode::All,
    };
    act(state, move |s| {
        *s.repeat_mode.lock().unwrap() = mode;
        s.save_settings();
        Ok(())
    })
    .await
}

pub async fn get_state(
    State(state): State<Arc<AppState>>,
) -> Result<Json<PlaybackState>, (StatusCode, String)> {
    tokio::task::spawn_blocking(move || Json(state.get_playback_state()))
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))
}
