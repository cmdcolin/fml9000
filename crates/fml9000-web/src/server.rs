use axum::extract::Request;
use axum::http::{header, HeaderMap, StatusCode};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use axum::routing::{delete, get, post, put};
use axum::Router;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use tower_http::services::ServeDir;

use crate::api::{
    browse, log, playback, playlists, queue, radio, shelf, sidebar, sources, thumbnails, youtube,
};
use crate::state::AppState;
use crate::ws;

fn from_another_site(headers: &HeaderMap) -> bool {
    let value = |name| headers.get(name).and_then(|v| v.to_str().ok());
    value(header::ORIGIN).zip(value(header::HOST)).is_some_and(|(origin, host)| {
        origin.split_once("://").map(|(_, rest)| rest) != Some(host)
    })
}

async fn same_site_only(request: Request, next: Next) -> Response {
    if from_another_site(request.headers()) {
        (StatusCode::FORBIDDEN, "Requests from other sites are not allowed").into_response()
    } else {
        next.run(request).await
    }
}

pub fn web_dir() -> PathBuf {
    std::env::var_os("FML9000_WEB_DIR")
        .map(PathBuf::from)
        .or_else(|| {
            let beside_binary = std::env::current_exe().ok()?.parent()?.join("static");
            beside_binary.is_dir().then_some(beside_binary)
        })
        .unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("static"))
}

pub fn create_router(state: Arc<AppState>) -> Router {
    let api = Router::new()
        .route("/sidebar", get(sidebar::get_sidebar))
        .route("/sources/{source_id}", get(sources::get_source_items))
        .route("/playback/state", get(playback::get_state))
        .route("/playback/play", post(playback::play))
        .route("/playback/pause", post(playback::pause))
        .route("/playback/resume", post(playback::resume))
        .route("/playback/stop", post(playback::stop))
        .route("/playback/next", post(playback::next))
        .route("/playback/prev", post(playback::prev))
        .route("/playback/seek", post(playback::seek))
        .route("/playback/volume", post(playback::volume))
        .route("/playback/shuffle", post(playback::set_shuffle))
        .route("/playback/repeat", post(playback::set_repeat))
        .route("/radio/next", post(radio::next))
        .route("/radio/walls", post(radio::walls))
        .route("/radio/pool", post(radio::pool))
        .route("/log", get(log::get_log))
        .route("/radio/keep", post(radio::keep))
        .route("/radio/dig", post(radio::dig))
        .route("/radio/play", post(radio::play))
        .route("/radio/sample", post(radio::sample))
        .route("/radio/let_play", post(radio::let_play))
        .route("/radio/veto", post(radio::veto))
        .route("/shelf", get(shelf::list))
        .route("/shelf/clear", post(shelf::clear))
        .route("/albums", get(browse::get_albums))
        .route("/albums/{artist}/{album}", get(browse::get_album_tracks))
        .route("/thumbnails", get(thumbnails::get_thumbnail))
        .route("/queue", post(queue::add))
        .route("/queue/clear", post(queue::clear))
        .route("/queue/remove", post(queue::remove))
        .route("/playlists", get(playlists::list))
        .route("/playlists", post(playlists::create))
        .route("/playlists/{id}", delete(playlists::delete))
        .route("/playlists/{id}", put(playlists::rename))
        .route("/playlists/{id}/items", get(playlists::get_items))
        .route("/playlists/{id}/items", post(playlists::add_item))
        .route("/playlists/{id}/items/remove", post(playlists::remove_item))
        .route("/youtube/channels", get(youtube::list_channels))
        .route("/youtube/channels", post(youtube::add_channel))
        .route("/youtube/channels/{id}", delete(youtube::delete_channel))
        .route("/youtube/channels/{id}/videos", get(youtube::get_channel_videos));

    Router::new()
        .nest("/api", api)
        .route("/ws", get(ws::ws_handler))
        .fallback_service(ServeDir::new(web_dir()))
        .layer(middleware::from_fn(same_site_only))
        .with_state(state)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn headers(origin: Option<&str>, host: &str) -> HeaderMap {
        let mut headers = HeaderMap::new();
        headers.insert(header::HOST, host.parse().unwrap());
        if let Some(origin) = origin {
            headers.insert(header::ORIGIN, origin.parse().unwrap());
        }
        headers
    }

    #[test]
    fn allows_the_page_itself_and_clients_without_an_origin() {
        assert!(!from_another_site(&headers(Some("http://pi.local:8080"), "pi.local:8080")));
        assert!(!from_another_site(&headers(None, "pi.local:8080")));
    }

    #[test]
    fn refuses_other_sites() {
        assert!(from_another_site(&headers(Some("https://evil.example"), "localhost:8080")));
        assert!(from_another_site(&headers(Some("null"), "localhost:8080")));
    }
}
