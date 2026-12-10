mod api;
mod log;
mod radio;
mod server;
mod shelf;
mod source;
mod state;
mod taste;
mod stream;
mod wall;
mod ws;

use state::{AppState, AudioCommand};

const TICK: std::time::Duration = std::time::Duration::from_millis(250);

fn refresh_youtube_channels(state: &AppState) {
    let channels = fml9000_core::get_youtube_channels().unwrap_or_default();
    if channels.is_empty() {
        return;
    }

    let now = chrono::Utc::now().naive_utc();
    let min_age = chrono::Duration::hours(6);
    let channels_to_refresh: Vec<_> = channels
        .iter()
        .filter(|c| {
            c.last_fetched
                .map(|lf| now - lf > min_age)
                .unwrap_or(true)
        })
        .collect();

    if channels_to_refresh.is_empty() {
        return;
    }

    println!(
        "Refreshing {} of {} YouTube channels (skipping recently checked)...",
        channels_to_refresh.len(),
        channels.len()
    );

    for (i, channel) in channels_to_refresh.iter().enumerate() {
        // Be polite: wait between channels
        if i > 0 {
            std::thread::sleep(std::time::Duration::from_secs(5));
        }

        let existing = match fml9000_core::get_video_ids_for_channel(channel.id) {
            Ok(ids) => ids,
            Err(e) => {
                eprintln!("  Failed to get video IDs for {}: {e}", channel.name);
                continue;
            }
        };

        let playlist_id = match fml9000_core::get_playlist_id_for_handle(
            channel.handle.as_deref().unwrap_or(&channel.channel_id),
        ) {
            Ok(id) => id,
            Err(e) => {
                eprintln!("  Failed to get playlist ID for {}: {e}", channel.name);
                continue;
            }
        };

        // Small pause between API calls for same channel
        std::thread::sleep(std::time::Duration::from_secs(2));

        let new_videos = match fml9000_core::fetch_new_videos(
            &playlist_id,
            &existing,
            false,
            |_, _| {},
        ) {
            Ok(v) => v,
            Err(e) => {
                eprintln!("  Failed to fetch new videos for {}: {e}", channel.name);
                continue;
            }
        };

        // Always update last_fetched so we don't retry immediately
        if let Err(e) = fml9000_core::update_channel_last_fetched(channel.id) {
            eprintln!("  Failed to update last_fetched: {e}");
        }

        if !new_videos.is_empty() {
            println!("  {} new videos for {}", new_videos.len(), channel.name);

            let videos_for_db: Vec<_> = new_videos
                .iter()
                .map(|v| {
                    (
                        v.video_id.clone(),
                        v.title.clone(),
                        None::<i32>,
                        v.thumbnail_url.clone(),
                        v.published_at,
                    )
                })
                .collect();

            if let Err(e) = fml9000_core::add_youtube_videos(channel.id, &videos_for_db) {
                eprintln!("  Failed to insert videos: {e}");
                continue;
            }

            state
                .new_video_counts
                .lock()
                .unwrap()
                .insert(channel.id, new_videos.len());

            if let Ok(json) = serde_json::to_string(&serde_json::json!({
                "type": "youtube_refresh",
                "channel_id": channel.id,
                "channel_name": channel.name,
                "new_count": new_videos.len(),
            })) {
                let _ = state.ws_broadcast.send(json);
            }
        }
    }
    println!("YouTube refresh complete.");
}

struct Options {
    bind: String,
    port: u16,
}

fn options() -> Options {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let flag = |name: &str| {
        args.iter()
            .position(|a| a == name)
            .and_then(|i| args.get(i + 1))
            .cloned()
    };
    Options {
        bind: flag("--bind").unwrap_or_else(|| "0.0.0.0".to_string()),
        port: flag("--port")
            .or_else(|| args.first().filter(|a| !a.starts_with("--")).cloned())
            .and_then(|p| p.parse().ok())
            .unwrap_or(8080),
    }
}

fn announce(options: &Options) {
    println!("fml9000-web listening on http://localhost:{}", options.port);
    let hostname = std::fs::read_to_string("/etc/hostname").ok();
    if let Some(name) = hostname.filter(|_| options.bind == "0.0.0.0") {
        println!("  on your network: http://{}.local:{}", name.trim(), options.port);
    }
    let index = server::web_dir().join("index.html");
    if !index.exists() {
        eprintln!(
            "  No web UI at {}. Build it with `pnpm build` in crates/fml9000-web/frontend, \
             or point FML9000_WEB_DIR at a built copy.",
            index.display()
        );
    }
}

#[tokio::main]
async fn main() {
    let options = options();

    println!("Initializing database...");
    if let Err(e) = fml9000_core::init_db() {
        eprintln!("Failed to initialize database: {e}");
        std::process::exit(1);
    }

    let settings: fml9000_core::CoreSettings = fml9000_core::settings::read_settings();

    let state = AppState::new();
    state
        .shuffle_enabled
        .store(settings.shuffle_enabled, std::sync::atomic::Ordering::Relaxed);
    *state.repeat_mode.lock().unwrap() = settings.repeat_mode;
    *state.volume.lock().unwrap() = settings.volume as f32;
    state.send_audio(AudioCommand::SetVolume(settings.volume as f32));

    // Background art extraction on startup
    tokio::task::spawn_blocking(|| {
        println!("Extracting album art...");
        let (extracted, total) =
            fml9000_core::thumbnail_cache::download_all_album_art(|done, total| {
                if done % 50 == 0 || done == total {
                    println!("  Album art: {done}/{total}");
                }
            });
        println!("Album art: extracted {extracted} new thumbnails from {total} albums");

        println!("Downloading video thumbnails...");
        let (downloaded, total) =
            fml9000_core::thumbnail_cache::download_all_video_thumbnails(|done, total| {
                if done % 50 == 0 || done == total {
                    println!("  Video thumbnails: {done}/{total}");
                }
            });
        println!("Video thumbnails: downloaded {downloaded} new from {total} videos");
    });

    let survey_state = state.clone();
    std::thread::spawn(move || survey_state.walls.survey());

    // Background YouTube channel refresh (every 6 hours, with polite delays)
    let refresh_state = state.clone();
    tokio::spawn(async move {
        tokio::time::sleep(std::time::Duration::from_secs(10)).await;
        loop {
            let rs = refresh_state.clone();
            tokio::task::spawn_blocking(move || refresh_youtube_channels(&rs)).await.ok();
            // Check every 6 hours
            tokio::time::sleep(std::time::Duration::from_secs(6 * 60 * 60)).await;
        }
    });

    let tick_state = state.clone();
    std::thread::spawn(move || loop {
        tick_state.tick();
        std::thread::sleep(TICK);
    });

    let broadcast_state = state.clone();
    std::thread::spawn(move || loop {
        broadcast_state.broadcast_state();
        std::thread::sleep(TICK);
    });

    let app = server::create_router(state);

    let listener = tokio::net::TcpListener::bind((options.bind.as_str(), options.port))
        .await
        .expect("Failed to bind");
    announce(&options);

    axum::serve(listener, app).await.expect("Server error");
}
