import { useEffect, useState } from "react";
import { notify, useStore } from "./state";
import { get, itemKey, keepNow, post } from "./api";
import { isShortcut } from "./Player";
import { coverUrl, cx, thumbnailUrl, videoThumbnailUrl } from "./util";
import type { ItemKey, PlaybackState, Pool, UpNext, Walls } from "./types";
import { Shelf } from "./Shelf";
import { OnAir } from "./OnAir";
import styles from "./Radio.module.css";

const MODE_CHOICES: { sampling: boolean; label: string }[] = [
  { sampling: false, label: "Whole tracks" },
  { sampling: true, label: "30s tastes" },
];

const WALL_CHOICES: { walls: Walls; label: string }[] = [
  { walls: "no", label: "No walls" },
  { walls: "any", label: "Anything" },
  { walls: "only", label: "Only walls" },
];

const POOL_CHOICES: { pool: Pool; label: string }[] = [
  { pool: "new", label: "New to me" },
  { pool: "any", label: "Anything" },
  { pool: "old", label: "Old friends" },
  { pool: "keeps", label: "My keeps" },
];

function send(
  action: "next" | "dig" | "walls" | "pool" | "play" | "sample" | "let_play" | "veto",
  body?: { walls: Walls } | { pool: Pool } | { on: boolean } | ItemKey,
) {
  return post(`radio/${action}`, body);
}

async function veto() {
  const next = useStore.getState().playback?.radio.next;
  if (next && (await send("veto"))) {
    notify(`Passed on “${next.title}” for a while`);
  }
}

function setSampling(on: boolean) {
  return useStore.getState().playback?.radio.sampling === on
    ? Promise.resolve(true)
    : send("sample", { on });
}

export function Radio() {
  const radio = useStore((s) => s.playback?.radio);
  const track = useStore((s) => s.playback?.current_track);
  const sampling = useStore((s) => s.playback?.sample != null);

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
        if (e.key === "d") void send("dig");
        else if (e.key === "l" && useStore.getState().playback?.sample) void send("let_play");
        else if (e.key === "x") void veto();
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
            <SampleBar />
            <div className={styles.actions}>
              <button onClick={() => void send("next")}>
                {radio?.tuning ? "Tuning..." : "Skip"} <kbd>n</kbd>
              </button>
              <button
                className={cx(track.kept && styles.on)}
                onClick={() => void keepNow()}
                disabled={track.kept}
              >
                {track.kept ? "Kept" : "Keep"} <kbd>k</kbd>
              </button>
              {sampling && (
                <button onClick={() => void send("let_play")}>
                  Let it play <kbd>l</kbd>
                </button>
              )}
              <button
                className={cx(radio?.digging != null && styles.on)}
                onClick={() => void send("dig")}
              >
                Dig <kbd>d</kbd>
              </button>
            </div>
            {radio?.next && <Next next={radio.next} />}
          </>
        ) : (
          <div className={styles.actions}>
            <button onClick={() => void send("next")}>
              {radio?.tuning ? "Tuning..." : "Tune in"}
            </button>
            <button onClick={() => void send("sample", { on: true })}>Sample the library</button>
          </div>
        )}
        <div className={styles.walls}>
          {MODE_CHOICES.map((choice) => (
            <button
              key={choice.label}
              className={cx((radio?.sampling ?? false) === choice.sampling && styles.on)}
              onClick={() => void setSampling(choice.sampling)}
            >
              {choice.label}
            </button>
          ))}
        </div>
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

function Next({ next }: { next: UpNext }) {
  const art = coverUrl(next);
  return (
    <div className={styles.next}>
      {art && <Thumb key={art} src={art} />}
      <div className={styles.nextText}>
        <span className={styles.nextLabel}>Up next</span>
        <span className={styles.nextTitle}>{next.title}</span>
        <span className={styles.nextMeta}>
          {next.artist} · <i>{next.why}</i>
        </span>
      </div>
      <button onClick={() => void veto()} title="Pass on this one for a while">
        Not this <kbd>x</kbd>
      </button>
    </div>
  );
}

function Thumb({ src }: { src: string }) {
  const [failed, setFailed] = useState(false);
  return failed ? (
    <div className={styles.nextThumb}>{"♫"}</div>
  ) : (
    <img className={styles.nextThumb} src={src} onError={() => setFailed(true)} />
  );
}

function SampleBar() {
  const sample = useStore((s) => s.playback?.sample);
  const position = useStore((s) => s.playback?.position_secs ?? 0);
  return (
    sample && (
      <div className={styles.sample} title="Moves on when the taste runs out">
        <div className={styles.sampleTrack}>
          <div
            className={styles.sampleFill}
            style={{
              width: `${Math.min(100, Math.max(0, ((position - sample.from_secs) / (sample.to_secs - sample.from_secs)) * 100))}%`,
            }}
          />
        </div>
        <span>{Math.ceil(Math.max(0, sample.to_secs - position))}s</span>
      </div>
    )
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
