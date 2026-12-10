import { create } from "zustand";
import type { PlaybackState, Source, TrackItem, View } from "./types";

interface Store {
  playback: PlaybackState | null;
  tracks: TrackItem[];
  trackSources: Source[];
  view: View;
  sources: string[];
  youtubeRefreshCount: number;
  listenCount: number;
  error: string | null;
  notice: { id: number; text: string } | null;
}

const params = new URLSearchParams(location.search);
const view = params.get("view");

export const useStore = create<Store>(() => ({
  playback: null,
  tracks: [],
  trackSources: [],
  view: view === "table" || view === "browse" ? view : "radio",
  sources: (params.get("source") ?? "all-tracks").split(",").filter(Boolean),
  youtubeRefreshCount: 0,
  listenCount: 0,
  error: null,
  notice: null,
}));

const NOTICE_MS = 2500;

export function notify(text: string) {
  const id = Date.now();
  useStore.setState({ notice: { id, text } });
  setTimeout(() => {
    if (useStore.getState().notice?.id === id) {
      useStore.setState({ notice: null });
    }
  }, NOTICE_MS);
}

export function connectWebSocket() {
  const proto = location.protocol === "https:" ? "wss:" : "ws:";
  const ws = new WebSocket(`${proto}//${location.host}/ws`);
  ws.onmessage = (e) => {
    const msg = JSON.parse(e.data);
    if (msg.type === "playback_state") {
      useStore.setState({ playback: msg.data });
    } else if (msg.type === "youtube_refresh") {
      useStore.setState((s) => ({ youtubeRefreshCount: s.youtubeRefreshCount + 1 }));
    } else if (msg.type === "listened") {
      useStore.setState((s) => ({ listenCount: s.listenCount + 1 }));
    }
  };
  ws.onclose = () => setTimeout(connectWebSocket, 2000);
}
