## fml9000

A music player written in Rust with multiple frontends: GTK4, TUI, Web, and CLI

## Features/concepts

- Inspired by foobar2000
- Multiple frontends sharing the same library and database:
  - **GTK4 GUI** (`fml9000-gtk`) - desktop app using `gtk4-rs` + libadwaita
  - **Web UI** (`fml9000-web`) - axum server + React frontend
  - **TUI** (`fml9000-tui`) - terminal UI using `ratatui`
  - **CLI scanner** (`fml9000-scan`) - command-line library management
  - **fzf browser** - shell script using fzf + mpv
- Plays youtube videos embedded in app
- Show embedded art, folder art, or youtube thumbnail
- Play audio with rust `rodio` library or `mpv` for youtube
- Add all videos from a youtube channel to your library
- Recently added, recently played, and playback queue auto playlists
- Optionally auto-scan one or more folders
- Keeps track metadata in `sqlite` database with `diesel`
- Not MPD based (could be good or bad depending on your point of view)


## Screenshot

![](img/1.png)
GUI with GTK

![](img/2.png)
TUI for the terminal, uses same database

![](img/3.png)
Web UI served by axum, uses same database


## Usage

```bash
git clone https://github.com/cmdcolin/fml9000
cd fml9000
cargo run -p fml9000-scan  # command-line library scanner
cargo run -p fml9000-tui   # terminal mode
cargo run -p fml9000-gtk   # gui mode
cargo run -p fml9000-web   # web server (http://localhost:8080)
```

### Web UI

The web frontend is built with React + TypeScript and served by an axum
(Rust) server. Audio plays server-side via rodio.

**Production mode** (serve pre-built frontend):
```bash
cd crates/fml9000-web/frontend
pnpm install
pnpm build
cd ../../..
cargo run -p fml9000-web  # http://localhost:8080
```

**Development mode** (Vite HMR + axum API):
```bash
./crates/fml9000-web/dev.sh  # starts both, open http://localhost:5173
```

Or run them separately:
```bash
cargo run -p fml9000-web                      # terminal 1 - axum on :8080
cd crates/fml9000-web/frontend && pnpm dev    # terminal 2 - vite on :5173
```

**Stack**: axum (Rust) server + React (with React Compiler) + TypeScript +
Vite 8 + CSS Modules

The track list is plain DOM (`trackGrid.ts`). Every row is in the page, and
`content-visibility` lets the browser skip layout for rows off screen.

**Features**:
- Radio mode (the default view), with Skip (`n`), Keep (`k`, saves to the
  "radio keeps" playlist) and Dig (`d`, more from this artist or channel). With
  the walls dial on "Anything", about one pick in four is from your YouTube
  channels
- The radio learns from what you do: artists and channels you keep or hear out
  come up more often, ones you skip in the first 30 seconds less, and a track
  skipped early sits out for 60 days. Old listens count for less (90-day
  half-life). Each pick says why it was chosen
- Up next: the radio shows its next pick before it plays. Not this (`x`) passes
  on it: that track sits out for 60 days and its artist or channel leans away
  half as much as for an early skip. Passes stay out of the on-air log
- Pool dial for radio: new to me (never played), anything, old friends
  (played before, not in the last 90 days), or my keeps
- "30s tastes" mode: the radio plays 30 seconds from a third of the way into
  each pick and moves on, so you can skim the library. Keep what grabs you, or
  Let it play (`l`) to hear the rest. A taste that runs out teaches the radio
  nothing; a keep or an early skip does
- Keep (`k`) works in every view, from the heart in the player bar or the track
  list's context menu
- Every play is logged in the `listens` table. The radio view shows this week's
  listening time, day streak, first listens and most played artists, and what
  was on air earlier; click an entry to hear it again
- YouTube audio streams through `yt-dlp` and `ffmpeg`
- A "new tapes" shelf under the radio: unplayed videos your channels published
  in the last 60 days. Playing one takes it off, and "Done with these" clears the
  rest
- Walls dial for radio: no walls, anything, or only walls. Harsh noise wall is
  detected from the audio with `ffmpeg`, in the background, and cached in
  `~/.config/fml9000/walls.tsv`
- Track list view with column sorting, search/filter
- Album browse grid with cover art thumbnails and "show more" pagination; the
  playing card is outlined, and an album's page has a Play album button
- Sidebar with auto playlists, user playlists, YouTube channels
- Multi-select mode (toggle with checkbox button) to merge multiple sources
- Playback controls: play/pause/stop/next/prev, seek bar, volume slider
- Shuffle and repeat mode toggles
- Right-click context menus (add to queue, keep, add to playlist or a new one),
  with a short notice confirming each
- WebSocket real-time playback state updates (250ms)
- Auto-advance to next track, play count tracking (50% threshold)
- Album art extracted on startup (embedded tags, folder images, any jpg/png fallback)
- YouTube video thumbnails from ytimg
- Keyboard shortcuts (Space, n, p, s, k, d, l)
- The browser tab shows what is playing
- Works on phones: compact layout, tap to play, installable to the home screen
- URL query params for view state (`?view=browse&source=channel-name`)
- Settings persistence (volume, shuffle, repeat saved to config.toml)
- Hover tooltips on browse cards with title, artist, genre, play count
- Dark theme (Catppuccin-inspired)


## TUI Keyboard Shortcuts

### Navigation

| Key           | Action                    |
| ------------- | ------------------------- |
| `j` / `Down`  | Move selection down       |
| `k` / `Up`    | Move selection up         |
| `h` / `Left`  | Collapse nav section      |
| `l` / `Right` | Expand nav section        |
| `Tab`         | Switch panel              |
| `Enter`       | Play / Select             |
| `/`           | Search                    |
| `Esc`         | Cancel / Close            |
| `1`-`6`       | Quick nav to auto playlists |

### Playback

| Key     | Action              |
| ------- | ------------------- |
| `Space` | Play / Pause        |
| `n`     | Next track          |
| `p`     | Previous track      |
| `s`     | Stop (or shuffle)   |
| `S`     | Toggle shuffle      |
| `r`     | Cycle repeat mode   |

### Actions

| Key           | Action                |
| ------------- | --------------------- |
| `a`           | Add to queue          |
| `y`           | Add YouTube channel   |
| `?`           | Show help             |
| `q`           | Quit                  |
| Right-click   | Context menu          |
| Double-click  | Play track            |

## Web UI Keyboard Shortcuts

| Key     | Action                    |
| ------- | ------------------------- |
| `Space` | Play / Pause              |
| `n`     | Next track / radio skip   |
| `p`     | Previous track            |
| `s`     | Stop                      |
| `k`     | Keep what is playing      |
| `d`     | Dig on this artist (radio)|
| `l`     | Let a taste play (radio)  |
| `x`     | Pass on up next (radio)   |

On a phone, tap a row or card to play it. Add the page to your home screen to
use it like an app.

## Run it on a Raspberry Pi

`fml9000-web` plays through the machine it runs on, so a Pi with speakers makes
a music server you control from your phone. A Pi 4 or 5 on 64-bit Raspberry Pi
OS works; plug in a USB DAC or use HDMI or the headphone jack.

Tagged releases include `fml9000-linux-arm64.tar.gz` with both binaries, the
web UI and the service file; unpack it into `~/.local/share/fml9000-web` and
skip to pointing it at your music. You still need `ffmpeg` and `yt-dlp`.

To build it yourself, install what playback needs, then build on the Pi (the
first build takes a while):

```bash
sudo apt install build-essential pkg-config libasound2-dev ffmpeg pipx
pipx install yt-dlp
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
cargo build --release -p fml9000-web -p fml9000-scan
```

Build the web UI on your desktop (`pnpm build` in
`crates/fml9000-web/frontend`) and copy `crates/fml9000-web/static` to the Pi,
or install Node and pnpm there and build it on the Pi. The server serves the
UI from a `static` folder next to its binary, or from `FML9000_WEB_DIR`.

```bash
mkdir -p ~/.local/share/fml9000-web
cp target/release/fml9000-web ~/.local/share/fml9000-web/
cp -r crates/fml9000-web/static ~/.local/share/fml9000-web/
```

Point it at your music:

- To start fresh, run `fml9000-scan /path/to/music`
- To bring over your desktop library, play history, playlists and wall cache,
  copy `~/.config/fml9000` to the Pi and mount the music drive at the same path
  it has on the desktop, since the library stores full file paths. Copying
  `walls.tsv` also spares the Pi from listening for walls in every track, which
  takes hours on a Pi

Run it as a service that starts at boot:

```bash
mkdir -p ~/.config/systemd/user
cp crates/fml9000-web/fml9000-web.service ~/.config/systemd/user/
systemctl --user enable --now fml9000-web
sudo loginctl enable-linger "$USER"
journalctl --user -u fml9000-web -f
```

On startup it prints its address on your network, such as
`http://raspberrypi.local:8080`. Anyone on your network can control it, and it
refuses requests from other websites, so don't expose the port to the internet.

Options:

- `--port 8080` and `--bind 0.0.0.0` choose where it listens; use
  `--bind 127.0.0.1` to keep it to the machine itself
- `FML9000_CONFIG_DIR` moves the library, settings and caches out of
  `~/.config/fml9000`
- `FML9000_WEB_DIR` serves the web UI from another folder

## CLI / Shell Usage

The library database is stored as SQLite at `~/.config/fml9000/library.db`, so
you can query it directly with `sqlite3`.

### Library Scanner

`fml9000-scan` is a standalone command-line tool for scanning your music library.

**First-time setup** (no config yet):
```bash
cargo run -p fml9000-scan
# Prompts you to enter music folder paths interactively
#   Add folder: ~/Music
#     Added: /home/user/Music
#   Add folder: ~/Downloads/Albums
#     Added: /home/user/Downloads/Albums
#   Add folder:
# Settings saved.
```

**Quick setup** (pass directories as arguments):
```bash
cargo run -p fml9000-scan ~/Music ~/Downloads/Albums
# Added 2 folder(s) to config.
# Scanning 2 folder(s)...
```

**Rescan** (if already configured):
```bash
cargo run -p fml9000-scan
# Scanning 1 folder(s)...
#   /home/user/Music
# 1234 tracks already in library
#
# Scanning: /home/user/Music
#   5678 files, 1234 existing, 42 new
#
# Scan complete:
#   5678 files found
#   1234 already up to date
#   42 added
#
# 3 tracks no longer found on disk. Remove from library? [y/N]
```

Features:
- Scans configured folders for audio files (mp3, flac, ogg, opus, wav, aac, m4a, etc.)
- Detects and prompts before removing stale tracks (files deleted from disk)
- Handles files without tags (adds with filename and duration only)
- Shows live progress with file counts
- Shares the same config and database as the GUI and TUI apps

### fzf + mpv browser

A script at `scripts/fml9000-fzf.sh` lets you browse and play your library from
the terminal using fzf and mpv.

```bash
./scripts/fml9000-fzf.sh            # Interactive menu (pick a category, then browse)
./scripts/fml9000-fzf.sh tracks     # Browse local tracks only
./scripts/fml9000-fzf.sh videos     # Browse youtube videos only
./scripts/fml9000-fzf.sh playlists  # Browse playlists
./scripts/fml9000-fzf.sh channels   # Browse youtube channels, then their videos
./scripts/fml9000-fzf.sh recent     # Recently played
```

### Export to text

```bash
./scripts/fml9000-fzf.sh export         # Full library dump (TSV)
./scripts/fml9000-fzf.sh export-tracks  # Tracks as TSV
./scripts/fml9000-fzf.sh export-videos  # Videos as TSV
```

### Ad-hoc queries

```bash
# List all tracks
sqlite3 -header -column ~/.config/fml9000/library.db \
  "SELECT artist, title, album FROM tracks ORDER BY artist;"

# Play a random track
mpv --no-video "$(sqlite3 ~/.config/fml9000/library.db \
  'SELECT filename FROM tracks ORDER BY RANDOM() LIMIT 1')"

# Play a random YouTube video
mpv "https://youtube.com/watch?v=$(sqlite3 ~/.config/fml9000/library.db \
  'SELECT video_id FROM youtube_videos ORDER BY RANDOM() LIMIT 1')"
```

## Notes

Still a very alpha quality software work in progress

This project started in 2022 pre-AI usage, but was revisited in 2026 using Claude Code

See also web version of youtube player https://cmdcolin.github.io/ytshuffle/
