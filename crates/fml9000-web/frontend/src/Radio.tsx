import { useEffect, useState } from "react";
import { useStore } from "./state";
import { get, itemKey, post } from "./api";
import { isShortcut } from "./Player";
import { cx, thumbnailUrl, videoThumbnailUrl } from "./util";
import type { ItemKey, PlaybackState, Pool, Walls } from "./types";
import { Shelf } from "./Shelf";
import { OnAir } from "./OnAir";
import styles from "./Radio.module.css";

const WALL_CHOICES: { walls: Walls; label: string }[] = [
  { walls: "no", label: "No walls" },
  { walls: "any", label: "Anything" },
  { walls: "only", label: "Only walls" },
];

const POOL_CHOICES: { pool: Pool; label: string }[] = [
  { pool: "new", label: "New to me" },
  { pool: "any", label: "Anything" },
  { pool: "old", label: "Old friends" },
];

export function Radio() {
  const radio = useStore((s) => s.playback?.radio);
  const track = useStore((s) => s.playback?.current_track);

  function send(
    action: "next" | "keep" | "dig" | "walls" | "pool" | "play",
    body?: { walls: Walls } | { pool: Pool } | ItemKey,
  ) {
    return post(`radio/${action}`, body);
  }

  function keep() {
    const now = useStore.getState().playback?.current_track;
    return now ? send("keep", itemKey(now)) : Promise.resolve(false);
  }

  useEffect(() => {
    void get<PlaybackState>("playback/state").then((s) => {
      if (!s.current_track && !s.radio.tuning) {
        void send("next");
      }
    });
  }, []);

  useEffect(() => {
    function onKeyDown(e: KeyboardEvent) {
      if (isShortcut(e)) {
        if (e.key === "k") void keep();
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
    <div className={styles.station}>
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
            {radio?.why && <div className={styles.why}>{radio.why}</div>}
            <div className={styles.actions}>
              <button onClick={() => void send("next")}>
                {radio?.tuning ? "Tuning..." : "Skip"} <kbd>n</kbd>
              </button>
              <button className={cx(radio?.kept && styles.on)} onClick={() => void keep()}>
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
          {POOL_CHOICES.map((choice) => (
            <button
              key={choice.pool}
              className={cx(radio?.pool === choice.pool && styles.on)}
              onClick={() => void send("pool", { pool: choice.pool })}
            >
              {choice.label}
            </button>
          ))}
        </div>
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
        <Shelf onPlay={(id) => void send("play", { youtube_video_id: id })} />
      </div>
      <OnAir onPlay={(entry) => void send("play", itemKey(entry))} />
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
