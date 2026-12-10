import { notify, useStore } from "./state";
import type { ItemKey, Source, TrackItem } from "./types";

async function request(path: string, init?: RequestInit) {
  const resp = await fetch(`/api/${path}`, init);
  if (!resp.ok) {
    const message = (await resp.text()) || resp.statusText;
    useStore.setState({ error: message });
    throw new Error(message);
  }
  return resp;
}

async function send(path: string, method: string, body?: unknown) {
  try {
    await request(path, {
      method,
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify(body),
    });
    useStore.setState({ error: null });
    return true;
  } catch {
    return false;
  }
}

export async function get<T>(path: string): Promise<T> {
  return (await request(path)).json();
}

export function post(path: string, body?: unknown) {
  return send(path, "POST", body);
}

export function put(path: string, body: unknown) {
  return send(path, "PUT", body);
}

export function del(path: string) {
  return send(path, "DELETE");
}

function sourcePath(source: Source) {
  return source.kind === "auto"
    ? `sources/${source.id}`
    : source.kind === "playlist"
      ? `playlists/${source.id}/items`
      : source.kind === "channel"
        ? `youtube/channels/${source.id}/videos`
        : `albums/${encodeURIComponent(source.artist)}/${encodeURIComponent(source.album)}`;
}

export function loadItems(source: Source) {
  return get<TrackItem[]>(sourcePath(source));
}

export function itemKey(item: { f?: string | null; video_db_id?: number | null }): ItemKey {
  return item.f ? { track_filename: item.f } : { youtube_video_id: item.video_db_id ?? undefined };
}

export function playFrom(sources: Source[], track: TrackItem, index: number, order?: number[]) {
  return post("playback/play", { sources, order, index, key: itemKey(track) });
}

export async function keep(item: {
  title?: string;
  t?: string;
  f?: string | null;
  video_db_id?: number | null;
}) {
  if (await post("radio/keep", itemKey(item))) {
    notify(`Kept “${item.title ?? item.t ?? "it"}”`);
  }
}

export function keepNow() {
  const now = useStore.getState().playback?.current_track;
  return now && !now.kept ? keep(now) : Promise.resolve();
}
