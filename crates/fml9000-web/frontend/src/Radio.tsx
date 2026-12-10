import { useEffect, useState } from "react";
import { useStore } from "./state";
import { get } from "./api";
import { cx, thumbnailUrl } from "./util";
import type { PlaybackState, Walls } from "./types";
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
  const [tuning, setTuning] = useState(false);

  async function send(action: "next" | "keep" | "dig" | "walls", body?: { walls: Walls }) {
    setTuning(true);
    const resp = await fetch(`/api/radio/${action}`, {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify(body),
    });
    setError(resp.ok ? null : await resp.text());
    setTuning(false);
  }

  useEffect(() => {
    void get("playback/state").then((s: PlaybackState) => {
      if (!s.current_track) {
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

  const filename = radio?.on ? radio.filename : null;

  return (
    <div className={styles.radio}>
      {filename && track ? (
        <>
          <Art key={filename} filename={filename} />
          <div className={styles.title}>{track.title}</div>
          <div className={styles.artist}>
            {track.artist} · {track.album}
          </div>
          <div className={styles.tags}>
            {radio?.is_wall && <span className={styles.tag}>wall</span>}
            {radio?.digging && <span className={styles.tag}>digging {radio.digging}</span>}
          </div>
          <div className={styles.actions}>
            <button onClick={() => void send("next")}>
              Skip <kbd>n</kbd>
            </button>
            <button className={cx(radio?.kept && styles.on)} onClick={() => void send("keep")}>
              {radio?.kept ? "Kept" : "Keep"} <kbd>k</kbd>
            </button>
            <button className={cx(radio?.digging != null && styles.on)} onClick={() => void send("dig")}>
              Dig <kbd>d</kbd>
            </button>
          </div>
        </>
      ) : (
        <div className={styles.actions}>
          <button onClick={() => void send("next")}>{tuning ? "Tuning..." : "Tune in"}</button>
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
    </div>
  );
}

function Art({ filename }: { filename: string }) {
  const [failed, setFailed] = useState(false);
  return failed ? (
    <div className={styles.art}>{"♫"}</div>
  ) : (
    <img className={styles.art} src={thumbnailUrl(filename)} onError={() => setFailed(true)} />
  );
}
