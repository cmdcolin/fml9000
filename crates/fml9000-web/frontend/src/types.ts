export interface TrackItem {
  kind?: string;
  f?: string;
  video_id?: string;
  video_db_id?: number;
  t?: string;
  ar?: string;
  al?: string;
  aa?: string;
  tr?: string;
  g?: string;
  d?: number;
  pc: number;
  lp?: string;
  ad?: string;
}

export interface PlaybackState {
  playing: boolean;
  paused: boolean;
  position_secs: number;
  duration_secs: number | null;
  current_track: {
    title: string;
    artist: string;
    album: string;
    duration_str: string;
    f: string | null;
    video_db_id: number | null;
  } | null;
  shuffle_enabled: boolean;
  repeat_mode: RepeatMode;
  volume: number;
  radio: Radio;
}

export type View = "radio" | "table" | "browse";

export interface Tape {
  id: number;
  video_id: string;
  title: string;
  channel: string;
}

export type RepeatMode = "off" | "all" | "one";

export type Walls = "no" | "any" | "only";

export interface Radio {
  on: boolean;
  tuning: boolean;
  walls: Walls;
  digging: { name: string } | null;
  filename: string | null;
  video_id: string | null;
  is_wall: boolean | null;
  kept: boolean;
}

export interface NavItem {
  id: string;
  db_id: number | null;
  label: string;
  kind: string;
  new_count?: number;
}

export interface SidebarData {
  auto_playlists: NavItem[];
  user_playlists: NavItem[];
  youtube_channels: NavItem[];
}

export interface AlbumItem {
  artist: string;
  album: string;
  representative_filename: string;
}

export interface PlaylistInfo {
  id: number;
  name: string;
  created_at: string;
}

export type Source =
  | { kind: "auto"; id: string }
  | { kind: "playlist"; id: number }
  | { kind: "channel"; id: number }
  | { kind: "album"; artist: string; album: string };

export interface ItemKey {
  track_filename?: string;
  youtube_video_id?: number;
}
