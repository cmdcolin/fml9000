CREATE TABLE listens (
  id INTEGER PRIMARY KEY AUTOINCREMENT NOT NULL,
  track_filename TEXT,
  youtube_video_id INTEGER,
  channel_id INTEGER,
  title TEXT NOT NULL,
  artist TEXT NOT NULL,
  started_at TIMESTAMP NOT NULL,
  heard_secs REAL NOT NULL,
  duration_secs REAL,
  ending TEXT NOT NULL,
  kept BOOLEAN NOT NULL DEFAULT 0,
  on_radio BOOLEAN NOT NULL DEFAULT 0
);

CREATE INDEX listens_started_at ON listens (started_at);
