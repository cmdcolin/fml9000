import { useEffect, useState } from "react";
import { useStore } from "./state";
import { get } from "./api";
import { cx, thumbnailUrl, videoThumbnailUrl } from "./util";
import type { PlaybackState, Walls } from "./types";
import { Shelf } from "./Shelf";
import styles from "./Radio.module.css";

const WALL_CHOICES: { walls: Walls; label: string }[] = [
  { walls: "no", label: "No walls" },
  { walls: "any", label: "Anything" },
  { walls: "only", label: "Only walls" },
];

export function Radio() {
  const radio = useStore((s) => s.playback?.radio);
  const track = useStore((s) => s.playback?.current_track);
  const [error, setError] = useState<string | null>(null);

  async function send(
    action: "next" | "keep" | "dig" | "walls" | "play",
    body?: { walls: Walls } | { id: number },
  ) {
    const resp = await fetch(`/api/radio/${action}`, {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify(body),
    });
    setError(resp.ok ? null : await resp.text());
  }

  useEffect(() => {
    void get("playback/state").then((s: PlaybackState) => {
      if (!s.current_track && !s.radio.tuning) {
        void send("next");
      }
    });
  }, []);

  useEffect(() => {
    function onKeyDown(e: KeyboardEvent) {
      if (!(e.target instanceof HTMLInputElement)) {
        if (e.key === "k") void send("keep");
        else if (e.key === "d") void send("dig");
      }
    }
    document.addEventListener("keydown", onKeyDown);
    return () => document.removeEventListener("keydown", onKeyDown);
  }, []);

  const art = !radio?.on
    ? null
    : radio.video_id
      ? videoThumbnailUrl(radio.video_id)
      : radio.filename
        ? thumbnailUrl(radio.filename)
        : null;

  return (
    <div className={styles.radio}>
      {art && track ? (
        <>
          <Art key={art} src={art} video={radio?.video_id != null} />
          <div className={styles.title}>{track.title}</div>
          <div className={styles.meta}>
            <span>{[track.artist, track.album].filter(Boolean).join(" · ")}</span>
            {radio?.is_wall && <span className={styles.tag}>wall</span>}
            {radio?.video_id && <span className={styles.tag}>youtube</span>}
            {radio?.digging && <span className={styles.tag}>digging {radio.digging.name}</span>}
          </div>
          <div className={styles.actions}>
            <button onClick={() => void send("next")}>
              {radio?.tuning ? "Tuning..." : "Skip"} <kbd>n</kbd>
            </button>
            <button className={cx(radio?.kept && styles.on)} onClick={() => void send("keep")}>
              {radio?.kept ? "Kept" : "Keep"} <kbd>k</kbd>
            </button>
            <button
              className={cx(radio?.digging != null && styles.on)}
              onClick={() => void send("dig")}
            >
              Dig <kbd>d</kbd>
            </button>
          </div>
        </>
      ) : (
        <div className={styles.actions}>
          <button onClick={() => void send("next")}>
            {radio?.tuning ? "Tuning..." : "Tune in"}
          </button>
        </div>
      )}
      <div className={styles.walls}>
        {WALL_CHOICES.map((choice) => (
          <button
            key={choice.walls}
            className={cx(radio?.walls === choice.walls && styles.on)}
            onClick={() => void send("walls", { walls: choice.walls })}
          >
            {choice.label}
          </button>
        ))}
      </div>
      {error && <div className={styles.error}>{error}</div>}
      <Shelf onPlay={(id) => void send("play", { id })} />
    </div>
  );
}

function Art({ src, video }: { src: string; video: boolean }) {
  const [failed, setFailed] = useState(false);
  return failed ? (
    <div className={styles.art}>{"♫"}</div>
  ) : (
    <img
      className={cx(styles.art, video && styles.video)}
      src={src}
      onError={() => setFailed(true)}
    />
  );
}
