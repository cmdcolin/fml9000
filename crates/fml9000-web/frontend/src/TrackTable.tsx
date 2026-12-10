import { useEffect, useMemo, useRef, useState } from "react";
import type { TrackItem, PlaylistInfo } from "./types";
import { useStore } from "./state";
import { post, get, itemKey, playFrom } from "./api";
import { cx, showContextMenu, touchScreen } from "./util";
import { COLUMNS, renderRows } from "./trackGrid";
import styles from "./TrackTable.module.css";

const collator = new Intl.Collator(undefined, { sensitivity: "base" });

interface Sort {
  key: keyof TrackItem;
  asc: boolean;
}

function visibleOrder(tracks: TrackItem[], query: string, sort: Sort | null) {
  const q = query.toLowerCase();
  const found = tracks
    .map((track, index) => ({ track, index }))
    .filter(
      ({ track: t }) =>
        !q || [t.t, t.ar, t.al, t.g].some((field) => field?.toLowerCase().includes(q)),
    );
  if (sort) {
    found.sort((a, b) => {
      const va = a.track[sort.key] ?? "";
      const vb = b.track[sort.key] ?? "";
      const order =
        typeof va === "number" && typeof vb === "number"
          ? va - vb
          : collator.compare(String(va), String(vb));
      return sort.asc ? order : -order;
    });
  }
  return found.map(({ index }) => index);
}

function isCurrent(
  track: TrackItem,
  file: string | null | undefined,
  video: number | null | undefined,
) {
  return file ? track.f === file : video != null && track.video_db_id === video;
}

function trackContextMenu(e: MouseEvent, track: TrackItem) {
  e.preventDefault();
  showContextMenu(e, [
    { label: "Add to Queue", action: () => void post("queue", itemKey(track)) },
    {
      label: "Add to Playlist...",
      action: async () => {
        const playlists = await get<PlaylistInfo[]>("playlists");
        if (playlists.length === 0) {
          alert("No playlists yet.");
        } else {
          showContextMenu(
            e,
            playlists.map((pl) => ({
              label: pl.name,
              action: () => void post(`playlists/${pl.id}/items`, itemKey(track)),
            })),
          );
        }
      },
    },
  ]);
}

function rowIndex(target: EventTarget) {
  const row = target instanceof Element ? target.closest("[data-index]") : null;
  return row ? Number(row.getAttribute("data-index")) : null;
}

export function TrackTable() {
  const tracks = useStore((s) => s.tracks);
  const trackSources = useStore((s) => s.trackSources);
  const playingFile = useStore((s) => s.playback?.current_track?.f);
  const playingVideo = useStore((s) => s.playback?.current_track?.video_db_id);
  const [query, setQuery] = useState("");
  const [sort, setSort] = useState<Sort | null>(null);
  const body = useRef<HTMLDivElement>(null);
  const order = useMemo(() => visibleOrder(tracks, query, sort), [tracks, query, sort]);

  useEffect(() => {
    if (body.current) {
      renderRows(body.current, tracks, order);
    }
  }, [tracks, order]);

  useEffect(() => {
    const rows = tracks.flatMap((track, index) => {
      const row = isCurrent(track, playingFile, playingVideo)
        ? body.current?.querySelector(`[data-index="${index}"]`)
        : null;
      return row ? [row] : [];
    });
    for (const row of rows) {
      row.setAttribute("data-playing", "");
    }
    return () => {
      for (const row of rows) {
        row.removeAttribute("data-playing");
      }
    };
  }, [playingFile, playingVideo, tracks, order]);

  function playRow(target: EventTarget) {
    const index = rowIndex(target);
    const track = index === null ? undefined : tracks[index];
    if (index !== null && track) {
      void playFrom(trackSources, track, order.indexOf(index), order);
    }
  }

  return (
    <>
      <div className={styles.searchBar}>
        <input
          type="text"
          className={styles.searchInput}
          placeholder="Search tracks..."
          value={query}
          onChange={(e) => setQuery(e.currentTarget.value)}
        />
        <span className={styles.trackCount}>{order.length} items</span>
      </div>
      <div className={styles.container}>
        <div className={styles.header}>
          {COLUMNS.map((col) => (
            <div
              key={col.key}
              className={cx(
                styles.th,
                sort?.key === col.key && (sort.asc ? styles.sortAsc : styles.sortDesc),
              )}
              onClick={() =>
                setSort({ key: col.key, asc: sort?.key === col.key ? !sort.asc : true })
              }
            >
              {col.label}
            </div>
          ))}
        </div>
        <div
          ref={body}
          className={styles.scroll}
          onDoubleClick={(e) => playRow(e.target)}
          onClick={(e) => {
            if (touchScreen) {
              playRow(e.target);
            }
          }}
          onContextMenu={(e) => {
            const index = rowIndex(e.target);
            const track = index === null ? undefined : tracks[index];
            if (track) {
              trackContextMenu(e.nativeEvent, track);
            }
          }}
        />
      </div>
    </>
  );
}
