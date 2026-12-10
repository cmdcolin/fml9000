use axum::http::StatusCode;
use axum::Json;
use fml9000_core::{add_to_queue, clear_queue, remove_from_queue};

use crate::source::ItemKey;

type Done = Result<Json<serde_json::Value>, (StatusCode, String)>;

async fn run(action: impl FnOnce() + Send + 'static) -> Done {
    tokio::task::spawn_blocking(action)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    Ok(Json(serde_json::json!({"ok": true})))
}

pub async fn add(Json(key): Json<ItemKey>) -> Done {
    run(move || key.load().iter().for_each(add_to_queue)).await
}

pub async fn remove(Json(key): Json<ItemKey>) -> Done {
    run(move || key.load().iter().for_each(remove_from_queue)).await
}

pub async fn clear() -> Done {
    run(clear_queue).await
}
