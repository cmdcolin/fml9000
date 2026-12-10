use axum::http::StatusCode;
use axum::Json;

use crate::shelf::{self, Tape};

async fn run<T: Send + 'static>(
    action: impl FnOnce() -> Result<T, String> + Send + 'static,
) -> Result<Json<T>, (StatusCode, String)> {
    tokio::task::spawn_blocking(action)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
        .map(Json)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))
}

pub async fn list() -> Result<Json<Vec<Tape>>, (StatusCode, String)> {
    run(shelf::new_tapes).await
}

#[derive(serde_derive::Deserialize)]
pub struct ClearRequest {
    pub up_to: i32,
}

pub async fn clear(Json(req): Json<ClearRequest>) -> Result<Json<()>, (StatusCode, String)> {
    run(move || shelf::clear(req.up_to)).await
}
