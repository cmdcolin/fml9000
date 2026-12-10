use fml9000_core::{
    add_to_playlist, compute_next_index, create_playlist, get_all_videos, get_channel_name_map,
    compute_prev_index, get_playlist_items, get_user_playlists, keep_last_listen, load_listens,
    load_track_by_filename, load_tracks, load_video_by_id, mark_as_played, pop_queue_front,
    record_listen, update_play_stats, AudioPlayer, MediaItem, NewListen, NextTrackResult,
};
use rodio::{Decoder, Source};
use std::fs::File;
use std::io::BufReader;
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{mpsc, Arc, Mutex, RwLock};
use std::time::Duration;
use tokio::sync::broadcast;

use crate::radio::{self, Dig, Keeps, Pool, Radio, Tuning, UpNext, Walls, SAMPLE_SECS};
use crate::source::{self, ItemKey};
use crate::stream::Stream;
use crate::taste::{Ending, Taste};
use crate::wall::WallCache;

const KEEPS_PLAYLIST: &str = "radio keeps";
const CANDIDATES: usize = 6;

#[derive(Clone, serde_derive::Serialize)]
pub struct PlaybackState {
    pub playing: bool,
    pub paused: bool,
    pub position_secs: f64,
    pub duration_secs: Option<f64>,
    pub current_track: Option<TrackInfo>,
    pub shuffle_enabled: bool,
    pub repeat_mode: String,
    pub volume: f32,
    pub radio: Radio,
    pub sample: Option<Sample>,
}

#[derive(Clone, serde_derive::Serialize)]
pub struct Sample {
    pub from_secs: f64,
    pub to_secs: f64,
}

#[derive(Clone, serde_derive::Serialize)]
pub struct TrackInfo {
    pub title: String,
    pub artist: String,
    pub album: String,
    pub duration_str: String,
    pub f: Option<String>,
    pub video_db_id: Option<i32>,
    pub video_id: Option<String>,
    pub kept: bool,
}

pub enum AudioCommand {
    PlayFile {
        path: String,
        respond: mpsc::Sender<Result<f64, String>>,
    },
    PlayStream(Box<Stream>),
    Pause,
    Resume,
    Stop,
    Seek(f64),
    SetVolume(f32),
    GetState(mpsc::Sender<AudioThreadState>),
}

pub struct AudioThreadState {
    pub playing: bool,
    pub paused: bool,
    pub empty: bool,
    pub position_secs: f64,
    pub duration_secs: Option<f64>,
    pub volume: f32,
}

fn run_audio_thread(rx: mpsc::Receiver<AudioCommand>) {
    let (audio, err) = AudioPlayer::new();
    if let Some(e) = err {
        eprintln!("Audio init warning: {e}");
    }
    let mut volume = 1.0f32;

    while let Ok(cmd) = rx.recv() {
        match cmd {
            AudioCommand::PlayFile { path, respond } => {
                let file = match File::open(&path) {
                    Ok(f) => BufReader::new(f),
                    Err(e) => {
                        let _ = respond.send(Err(format!("Cannot open file: {e}")));
                        continue;
                    }
                };
                let source = match Decoder::new(file) {
                    Ok(s) => s,
                    Err(e) => {
                        let _ = respond.send(Err(format!("Cannot decode file: {e}")));
                        continue;
                    }
                };
                use rodio::Source;
                let duration = source.total_duration();
                audio.play_source(source, duration);
                audio.set_volume(volume);
                let _ = respond.send(Ok(duration.map(|d| d.as_secs_f64()).unwrap_or(0.0)));
            }
            AudioCommand::PlayStream(stream) => {
                let duration = stream.total_duration();
                audio.play_source(*stream, duration);
                audio.set_volume(volume);
            }
            AudioCommand::Pause => audio.pause(),
            AudioCommand::Resume => audio.play(),
            AudioCommand::Stop => {
                audio.stop();
                audio.clear_duration();
            }
            AudioCommand::Seek(pos) => audio.try_seek(Duration::from_secs_f64(pos)),
            AudioCommand::SetVolume(v) => {
                volume = v;
                audio.set_volume(v);
            }
            AudioCommand::GetState(respond) => {
                let _ = respond.send(AudioThreadState {
                    playing: audio.is_playing(),
                    paused: audio.is_paused(),
                    empty: audio.is_empty(),
                    position_secs: audio.get_pos().as_secs_f64(),
                    duration_secs: audio.get_duration().map(|d| d.as_secs_f64()),
                    volume,
                });
            }
        }
    }
}

fn keeps_id() -> Option<i32> {
    get_user_playlists()
        .ok()?
        .iter()
        .find(|p| p.name == KEEPS_PLAYLIST)
        .map(|p| p.id)
}

fn listen_to(item: &MediaItem, artist: String, duration_secs: Option<f64>) -> NewListen {
    NewListen {
        track_filename: item.track_filename().map(str::to_string),
        youtube_video_id: item.video_db_id(),
        channel_id: item.as_video().map(|v| v.channel_id),
        title: item.title().to_string(),
        artist,
        started_at: chrono::Utc::now().naive_utc(),
        heard_secs: 0.0,
        duration_secs: duration_secs.filter(|secs| *secs > 0.0),
        ending: String::new(),
        kept: false,
        on_radio: false,
    }
}

fn load_keeps() -> Keeps {
    keeps_id()
        .and_then(|id| get_playlist_items(id).ok())
        .map(|items| Keeps::of(&items))
        .unwrap_or_default()
}

enum PlayStats {
    None,
    Track {
        filename: String,
        duration_secs: f64,
        counted: bool,
    },
    Video {
        id: i32,
        duration_secs: f64,
        counted: bool,
    },
}

pub struct AppState {
    audio_tx: mpsc::Sender<AudioCommand>,
    playlist_items: RwLock<Vec<MediaItem>>,
    current_index: RwLock<Option<usize>>,
    pub shuffle_enabled: AtomicBool,
    pub repeat_mode: Mutex<fml9000_core::RepeatMode>,
    pub ws_broadcast: broadcast::Sender<String>,
    was_playing: AtomicBool,
    play_stats: Mutex<PlayStats>,
    pub volume: Mutex<f32>,
    pub new_video_counts: Mutex<HashMap<i32, usize>>,
    pub walls: WallCache,
    now_playing: RwLock<Option<NowPlaying>>,
    radio: Mutex<Radio>,
    picking: Mutex<()>,
    requests: AtomicU64,
    listening: Mutex<Option<NewListen>>,
    span: Mutex<Span>,
}

#[derive(Clone, Copy, Default)]
struct Span {
    from_secs: f64,
    sample_until: Option<f64>,
}

struct NowPlaying {
    item: MediaItem,
    info: TrackInfo,
}

impl AppState {
    pub fn new() -> Arc<Self> {
        let (audio_tx, audio_rx) = mpsc::channel();
        std::thread::spawn(move || run_audio_thread(audio_rx));

        let (ws_tx, _) = broadcast::channel(64);

        Arc::new(Self {
            audio_tx,
            playlist_items: RwLock::new(Vec::new()),
            current_index: RwLock::new(None),
            shuffle_enabled: AtomicBool::new(false),
            repeat_mode: Mutex::new(fml9000_core::RepeatMode::All),
            ws_broadcast: ws_tx,
            was_playing: AtomicBool::new(false),
            play_stats: Mutex::new(PlayStats::None),
            volume: Mutex::new(1.0),
            new_video_counts: Mutex::new(HashMap::new()),
            walls: WallCache::load(),
            now_playing: RwLock::new(None),
            radio: Mutex::new(Radio::default()),
            picking: Mutex::new(()),
            requests: AtomicU64::new(0),
            listening: Mutex::new(None),
            span: Mutex::new(Span::default()),
        })
    }

    pub fn send_audio(&self, cmd: AudioCommand) {
        let _ = self.audio_tx.send(cmd);
    }

    pub fn get_audio_state(&self) -> AudioThreadState {
        let (tx, rx) = mpsc::channel();
        self.send_audio(AudioCommand::GetState(tx));
        rx.recv().unwrap_or(AudioThreadState {
            playing: false,
            paused: false,
            empty: true,
            position_secs: 0.0,
            duration_secs: None,
            volume: 1.0,
        })
    }

    pub fn play_file(&self, path: &str) -> Result<f64, String> {
        let (tx, rx) = mpsc::channel();
        self.send_audio(AudioCommand::PlayFile {
            path: path.to_string(),
            respond: tx,
        });
        rx.recv().map_err(|e| format!("Audio thread error: {e}"))?
    }

    pub fn play_from(
        &self,
        sources: &[source::Source],
        order: Option<&[usize]>,
        index: usize,
        key: &ItemKey,
    ) -> Result<(), String> {
        let items = source::arrange(source::load_all(sources)?, order);
        let index = source::find(&items, key, index)
            .ok_or("That item is no longer in this list. Reload and try again.")?;
        *self.playlist_items.write().unwrap() = items;
        self.play_index(index)
    }

    fn play_index(&self, index: usize) -> Result<(), String> {
        let item = self
            .playlist_items
            .read()
            .unwrap()
            .get(index)
            .cloned()
            .ok_or("Index out of range")?;
        if self.play_item(&item)? {
            *self.current_index.write().unwrap() = Some(index);
            self.radio.lock().unwrap().on = false;
            self.broadcast_state();
        }
        Ok(())
    }

    fn supersede(&self) -> u64 {
        self.requests.fetch_add(1, Ordering::SeqCst) + 1
    }

    fn begin_listen(&self, item: &MediaItem, info: &TrackInfo, duration_secs: f64) {
        *self.listening.lock().unwrap() =
            Some(listen_to(item, info.artist.clone(), Some(duration_secs)));
    }

    fn end_listen(&self, ending: Ending) {
        let mut listening = self.listening.lock().unwrap();
        if let Some(mut listen) = listening.take() {
            let elapsed = (chrono::Utc::now().naive_utc() - listen.started_at).as_seconds_f64();
            let from = self.span.lock().unwrap().from_secs;
            let reached = match ending {
                Ending::Finished => listen.duration_secs.unwrap_or(elapsed + from),
                Ending::Skipped | Ending::Stopped | Ending::Sampled => {
                    self.get_audio_state().position_secs
                }
                Ending::Vetoed => from,
            };
            listen.heard_secs = (reached - from).max(0.0);
            listen.ending = ending.as_str().to_string();
            match record_listen(&listen) {
                Ok(()) => {
                    let _ = self
                        .ws_broadcast
                        .send(serde_json::json!({ "type": "listened" }).to_string());
                }
                Err(e) => eprintln!("Failed to record listen: {e}"),
            }
        }
    }

    fn update_listen(&self, change: impl FnOnce(&mut NewListen)) {
        if let Some(listen) = self.listening.lock().unwrap().as_mut() {
            change(listen);
        }
    }

    fn play_item(&self, item: &MediaItem) -> Result<bool, String> {
        self.end_listen(Ending::Skipped);
        *self.span.lock().unwrap() = Span::default();
        let request = self.supersede();
        let stats = match item {
            MediaItem::Track(track) => Some(PlayStats::Track {
                filename: track.filename.clone(),
                duration_secs: Some(self.play_file(&track.filename)?)
                    .filter(|secs| *secs > 0.0)
                    .or(track.duration_seconds.map(f64::from))
                    .unwrap_or(0.0),
                counted: false,
            }),
            MediaItem::Video(video) => {
                self.was_playing.store(false, Ordering::Relaxed);
                self.send_audio(AudioCommand::Stop);
                let stream = Stream::youtube(&video.video_id)?;
                (self.requests.load(Ordering::SeqCst) == request).then(|| {
                    let duration_secs = stream
                        .total_duration()
                        .map(|d| d.as_secs_f64())
                        .or(video.duration_seconds.map(f64::from))
                        .unwrap_or(0.0);
                    self.send_audio(AudioCommand::PlayStream(Box::new(stream)));
                    PlayStats::Video {
                        id: video.id,
                        duration_secs,
                        counted: false,
                    }
                })
            }
        };
        let started = stats.is_some();
        if let Some(stats) = stats {
            let duration_secs = match stats {
                PlayStats::Track { duration_secs, .. } | PlayStats::Video { duration_secs, .. } => {
                    duration_secs
                }
                PlayStats::None => 0.0,
            };
            let info = TrackInfo {
                title: item.title().to_string(),
                artist: item.artist_with_channel_names(&get_channel_name_map()),
                album: item.album().to_string(),
                duration_str: item.duration_str(),
                f: item.track_filename().map(str::to_string),
                video_db_id: item.video_db_id(),
                video_id: item.youtube_video_id().map(str::to_string),
                kept: load_keeps().contains(item),
            };
            self.was_playing.store(true, Ordering::Relaxed);
            *self.play_stats.lock().unwrap() = stats;
            self.begin_listen(item, &info, duration_secs);
            *self.now_playing.write().unwrap() = Some(NowPlaying {
                item: item.clone(),
                info,
            });

            let item_clone = item.clone();
            std::thread::spawn(move || mark_as_played(&item_clone));
        }
        Ok(started)
    }

    pub fn radio_next(&self) -> Result<(), String> {
        self.while_tuning(Self::tune)
    }

    pub fn radio_play(&self, key: &ItemKey) -> Result<(), String> {
        self.while_tuning(|state| {
            let item = key.load().ok_or("That is no longer in the library")?;
            state.radio.lock().unwrap().digging = None;
            if state.play_item(&item)? {
                state.go_on_air(&item, None);
                let stale = state
                    .radio
                    .lock()
                    .unwrap()
                    .next
                    .as_ref()
                    .is_none_or(|next| radio::same(&next.item, &item));
                if stale {
                    state.line_up()?;
                }
            }
            Ok(())
        })
    }

    fn while_tuning(&self, action: impl FnOnce(&Self) -> Result<(), String>) -> Result<(), String> {
        let _picking = self.picking.lock().unwrap();
        self.radio.lock().unwrap().tuning = true;
        let result = action(self);
        self.radio.lock().unwrap().tuning = false;
        result
    }

    fn candidates(&self) -> Result<Vec<UpNext>, String> {
        let tracks = load_tracks()?;
        let videos = get_all_videos()?;
        let channel_names = get_channel_name_map();
        let now = chrono::Utc::now().naive_utc();
        let taste = Taste::learn(&load_listens().unwrap_or_default(), now);
        let keeps = load_keeps();
        let (walls, pool, digging) = {
            let radio = self.radio.lock().unwrap();
            (radio.walls, radio.pool, radio.digging.clone())
        };
        let tuning = Tuning {
            walls,
            pool,
            digging: digging.as_ref(),
            cache: &self.walls,
            taste: &taste,
            keeps: &keeps,
            now,
        };

        let mut candidates: Vec<UpNext> = Vec::new();
        for pick in std::iter::repeat_with(|| radio::pick(&tracks, &videos, &channel_names, &tuning))
            .take(CANDIDATES)
            .flatten()
        {
            if !candidates.iter().any(|c| radio::same(&c.item, &pick.item)) {
                candidates.push(UpNext::of(pick, &channel_names));
            }
        }
        Ok(candidates)
    }

    fn tune(&self) -> Result<(), String> {
        let (lined_up, pool, walls, sampling) = {
            let mut radio = self.radio.lock().unwrap();
            (radio.next.take(), radio.pool, radio.walls, radio.sampling)
        };
        let mut candidates = lined_up.into_iter().chain(self.candidates()?);

        let played = candidates
            .by_ref()
            .find_map(|pick| match self.play_item(&pick.item) {
                Ok(started) => Some(started.then_some(pick)),
                Err(e) => {
                    eprintln!("Radio could not play {}: {e}", pick.title);
                    None
                }
            })
            .ok_or(match (pool, walls) {
                (Pool::Keeps, _) => "Nothing kept yet. Keep a few things you like first.",
                (_, Walls::Only) => "No walls found yet, still listening",
                _ => "Nothing playable found. Is the music drive mounted?",
            })?;

        if let Some(pick) = played {
            self.go_on_air(&pick.item, Some(pick.why.clone()));
            if sampling {
                self.start_sample();
            }
            self.radio.lock().unwrap().next =
                candidates.find(|c| !radio::same(&c.item, &pick.item));
        }
        Ok(())
    }

    fn line_up(&self) -> Result<(), String> {
        let playing = self
            .now_playing
            .read()
            .unwrap()
            .as_ref()
            .map(|now| now.item.clone());
        let next = self
            .candidates()?
            .into_iter()
            .find(|c| playing.as_ref().is_none_or(|p| !radio::same(&c.item, p)));
        self.radio.lock().unwrap().next = next;
        Ok(())
    }

    fn line_up_again(&self) -> Result<(), String> {
        self.radio.lock().unwrap().next = None;
        if self.radio_on() {
            self.while_tuning(Self::line_up)
        } else {
            Ok(())
        }
    }

    pub fn radio_veto(&self) -> Result<(), String> {
        self.while_tuning(|state| {
            let vetoed = state.radio.lock().unwrap().next.take();
            if let Some(next) = vetoed {
                let duration_secs = match &next.item {
                    MediaItem::Track(track) => track.duration_seconds,
                    MediaItem::Video(video) => video.duration_seconds,
                };
                record_listen(&NewListen {
                    ending: Ending::Vetoed.as_str().to_string(),
                    on_radio: true,
                    ..listen_to(&next.item, next.artist, duration_secs.map(f64::from))
                })?;
            }
            state.line_up()
        })
    }

    fn start_sample(&self) {
        let duration = self
            .listening
            .lock()
            .unwrap()
            .as_ref()
            .and_then(|listen| listen.duration_secs)
            .unwrap_or(0.0);
        let from = radio::sample_start(duration);
        if from > 0.0 {
            self.send_audio(AudioCommand::Seek(from));
        }
        *self.span.lock().unwrap() = Span {
            from_secs: from,
            sample_until: Some(from + SAMPLE_SECS),
        };
    }

    pub fn radio_set_sampling(&self, on: bool) -> Result<(), String> {
        self.radio.lock().unwrap().sampling = on;
        if on {
            self.radio_next()
        } else {
            self.radio_let_play();
            Ok(())
        }
    }

    pub fn radio_let_play(&self) {
        self.span.lock().unwrap().sample_until = None;
    }

    fn sample_over(&self, position_secs: f64) -> bool {
        self.span
            .lock()
            .unwrap()
            .sample_until
            .is_some_and(|until| position_secs >= until)
    }

    fn go_on_air(&self, item: &MediaItem, why: Option<String>) {
        self.update_listen(|listen| listen.on_radio = true);
        let is_wall = item.as_track().and_then(|t| {
            self.walls
                .check(&t.filename, t.duration_seconds.unwrap_or(0))
        });
        *self.current_index.write().unwrap() = None;
        let mut radio = self.radio.lock().unwrap();
        radio.on = true;
        radio.filename = item.track_filename().map(str::to_string);
        radio.video_id = item.youtube_video_id().map(str::to_string);
        radio.is_wall = is_wall;
        radio.why = why;
    }

    pub fn radio_set_pool(&self, pool: Pool) -> Result<(), String> {
        {
            let mut radio = self.radio.lock().unwrap();
            radio.pool = pool;
            radio.digging = None;
        }
        self.line_up_again()
    }

    pub fn radio_set_walls(&self, walls: Walls) -> Result<(), String> {
        let unwanted = {
            let mut radio = self.radio.lock().unwrap();
            radio.walls = walls;
            radio.digging = None;
            radio.next = None;
            radio.on
                && match walls {
                    Walls::No => radio.is_wall == Some(true),
                    Walls::Only => radio.is_wall != Some(true),
                    Walls::Any => false,
                }
        };
        if unwanted {
            self.radio_next()
        } else {
            self.line_up_again()
        }
    }

    pub fn radio_toggle_dig(&self) -> Result<(), String> {
        let found = self.now_playing.read().unwrap().as_ref().and_then(|now| {
            match &now.item {
                MediaItem::Track(track) => track
                    .artist
                    .clone()
                    .map(|name| Dig::Artist { name }),
                MediaItem::Video(video) => Some(Dig::Channel {
                    id: video.channel_id,
                    name: now.info.artist.clone(),
                }),
            }
        });
        {
            let mut radio = self.radio.lock().unwrap();
            radio.digging = match radio.digging {
                Some(_) => None,
                None => found,
            };
        }
        self.line_up_again()
    }

    pub fn radio_keep(&self, key: &ItemKey) -> Result<(), String> {
        let item = key.load().ok_or("That is no longer in the library")?;
        let id = match keeps_id() {
            Some(id) => id,
            None => create_playlist(KEEPS_PLAYLIST)?,
        };
        if !load_keeps().contains(&item) {
            add_to_playlist(id, &item)?;
        }

        let mut listening = self.listening.lock().unwrap();
        match listening.as_mut() {
            Some(listen)
                if listen.track_filename.as_deref() == item.track_filename()
                    && listen.youtube_video_id == item.video_db_id() =>
            {
                listen.kept = true;
            }
            _ => keep_last_listen(&item)?,
        }
        drop(listening);

        if let Some(now) = self.now_playing.write().unwrap().as_mut() {
            if key.matches(&now.item) {
                now.info.kept = true;
            }
        }
        Ok(())
    }

    pub fn radio_on(&self) -> bool {
        self.radio.lock().unwrap().on
    }

    pub fn play_next(&self) -> Result<(), String> {
        if self.radio_on() {
            self.radio_next().inspect_err(|_| self.stop())
        } else {
            match pop_queue_front() {
                Some(item) => self.play_queued(&item),
                None => self.play_next_in_list(),
            }
        }
    }

    fn play_queued(&self, item: &MediaItem) -> Result<(), String> {
        if self.play_item(item)? {
            self.radio.lock().unwrap().on = false;
            self.broadcast_state();
        }
        Ok(())
    }

    fn play_next_in_list(&self) -> Result<(), String> {
        let current_index = *self.current_index.read().unwrap();
        let playlist_len = self.playlist_items.read().unwrap().len();
        let shuffle = self.shuffle_enabled.load(Ordering::Relaxed);
        let repeat = *self.repeat_mode.lock().unwrap();

        match compute_next_index(current_index, playlist_len, shuffle, repeat) {
            NextTrackResult::PlayIndex(idx) => self.play_index(idx),
            NextTrackResult::Stop => {
                self.stop();
                Ok(())
            }
        }
    }

    pub fn play_prev(&self) -> Result<(), String> {
        if self.radio_on() {
            self.send_audio(AudioCommand::Seek(0.0));
            Ok(())
        } else {
            let current_index = *self.current_index.read().unwrap();
            let playlist_len = self.playlist_items.read().unwrap().len();
            match compute_prev_index(current_index, playlist_len) {
                NextTrackResult::PlayIndex(idx) => self.play_index(idx),
                NextTrackResult::Stop => {
                    self.stop();
                    Ok(())
                }
            }
        }
    }

    pub fn tick(&self) {
        let audio = self.get_audio_state();

        // Check play stats (50% threshold)
        if let Some(duration_secs) = audio.duration_secs {
            if duration_secs > 0.0 {
                let mut stats = self.play_stats.lock().unwrap();
                match &mut *stats {
                    PlayStats::Track {
                        filename,
                        duration_secs: dur,
                        counted,
                    } => {
                        if !*counted && *dur > 0.0 && audio.position_secs >= *dur * 0.5 {
                            *counted = true;
                            let fname = filename.clone();
                            std::thread::spawn(move || {
                                if let Some(track) = load_track_by_filename(&fname) {
                                    update_play_stats(&MediaItem::Track(track));
                                }
                            });
                        }
                    }
                    PlayStats::Video {
                        id,
                        duration_secs: dur,
                        counted,
                    } => {
                        if !*counted && *dur > 0.0 && audio.position_secs >= *dur * 0.5 {
                            *counted = true;
                            let vid_id = *id;
                            std::thread::spawn(move || {
                                if let Some(video) = load_video_by_id(vid_id) {
                                    update_play_stats(&MediaItem::Video(video));
                                }
                            });
                        }
                    }
                    PlayStats::None => {}
                }
            }
        }

        if audio.playing && self.sample_over(audio.position_secs) {
            self.end_listen(Ending::Sampled);
            if let Err(e) = self.play_next() {
                eprintln!("Could not play the next sample: {e}");
            }
        } else if audio.empty && !audio.paused && self.was_playing.swap(false, Ordering::Relaxed) {
            self.end_listen(Ending::Finished);
            if let Err(e) = self.play_next() {
                eprintln!("Could not play the next item: {e}");
            }
        } else if audio.playing {
            self.was_playing.store(true, Ordering::Relaxed);
        }
    }

    pub fn stop(&self) {
        self.end_listen(Ending::Stopped);
        *self.span.lock().unwrap() = Span::default();
        self.supersede();
        self.send_audio(AudioCommand::Stop);
        *self.current_index.write().unwrap() = None;
        *self.now_playing.write().unwrap() = None;
        self.radio.lock().unwrap().on = false;
        self.was_playing.store(false, Ordering::Relaxed);
        *self.play_stats.lock().unwrap() = PlayStats::None;
        self.broadcast_state();
    }

    pub fn get_playback_state(&self) -> PlaybackState {
        let audio = self.get_audio_state();
        let current_track = self
            .now_playing
            .read()
            .unwrap()
            .as_ref()
            .map(|now| now.info.clone());
        let repeat_mode = *self.repeat_mode.lock().unwrap();

        PlaybackState {
            playing: audio.playing,
            paused: audio.paused,
            position_secs: audio.position_secs,
            duration_secs: audio.duration_secs,
            current_track,
            shuffle_enabled: self.shuffle_enabled.load(Ordering::Relaxed),
            repeat_mode: format!("{:?}", repeat_mode).to_lowercase(),
            volume: audio.volume,
            radio: self.radio.lock().unwrap().clone(),
            sample: {
                let span = *self.span.lock().unwrap();
                span.sample_until.map(|until| Sample {
                    from_secs: span.from_secs,
                    to_secs: until,
                })
            },
        }
    }

    pub fn broadcast_state(&self) {
        if self.ws_broadcast.receiver_count() > 0 {
            let state = self.get_playback_state();
            if let Ok(json) = serde_json::to_string(&serde_json::json!({
                "type": "playback_state",
                "data": state,
            })) {
                let _ = self.ws_broadcast.send(json);
            }
        }
    }

    pub fn save_settings(&self) {
        let shuffle = self.shuffle_enabled.load(Ordering::Relaxed);
        let repeat = *self.repeat_mode.lock().unwrap();
        let volume = *self.volume.lock().unwrap();

        let mut settings: fml9000_core::CoreSettings = fml9000_core::settings::read_settings();
        settings.shuffle_enabled = shuffle;
        settings.repeat_mode = repeat;
        settings.volume = volume as f64;

        if let Err(e) = fml9000_core::settings::write_settings(&settings) {
            eprintln!("Failed to save settings: {e}");
        }
    }
}
