import { useEffect, useState } from "react";
import { useStore } from "./state";
import { keepNow, post } from "./api";
import { coverUrl, cx, fmtDur } from "./util";
import type { RepeatMode } from "./types";
import { Icon } from "./Icon";
import styles from "./Player.module.css";

const NEXT_REPEAT: Record<RepeatMode, RepeatMode> = { off: "all", all: "one", one: "off" };

function togglePlay() {
  const s = useStore.getState().playback;
  if (s?.playing) {
    void post("playback/pause");
  } else if (s?.paused) {
    void post("playback/resume");
  }
}

export function isShortcut(e: KeyboardEvent) {
  return !(
    e.repeat ||
    e.ctrlKey ||
    e.metaKey ||
    e.altKey ||
    e.target instanceof HTMLInputElement ||
    e.target instanceof HTMLTextAreaElement
  );
}

function onKeyDown(e: KeyboardEvent) {
  if (isShortcut(e)) {
    if (e.key === " ") {
      e.preventDefault();
      togglePlay();
    } else if (e.key === "n") void post("playback/next");
    else if (e.key === "p") void post("playback/prev");
    else if (e.key === "s") void post("playback/stop");
    else if (e.key === "k") void keepNow();
  }
}

function Cover({ src }: { src: string | undefined }) {
  const [failed, setFailed] = useState(false);
  return src && !failed ? (
    <img className={styles.cover} src={src} onError={() => setFailed(true)} />
  ) : (
    <div className={styles.cover}>{"♫"}</div>
  );
}

export function Player() {
  const state = useStore((s) => s.playback);
  const [seekDraft, setSeekDraft] = useState<number | null>(null);
  const [volumeDraft, setVolumeDraft] = useState<number | null>(null);

  useEffect(() => {
    document.addEventListener("keydown", onKeyDown);
    return () => document.removeEventListener("keydown", onKeyDown);
  }, []);

  const duration = state?.duration_secs ?? 0;
  const position = state?.position_secs ?? 0;
  const seekValue = seekDraft ?? (duration > 0 ? Math.round((position / duration) * 1000) : 0);
  const repeat = state?.repeat_mode ?? "all";
  const shuffle = state?.shuffle_enabled ?? false;
  const track = state?.current_track;
  const playing = state?.playing ?? false;
  const tabTitle = track ? `${playing ? "▶ " : ""}${track.title} · ${track.artist}` : "fml9000";

  useEffect(() => {
    document.title = tabTitle;
  }, [tabTitle]);

  function commitSeek() {
    if (seekDraft !== null && duration > 0) {
      void post("playback/seek", { position_secs: (seekDraft / 1000) * duration });
    }
    setSeekDraft(null);
  }

  function commitVolume() {
    if (volumeDraft !== null) {
      void post("playback/volume", { volume: volumeDraft / 100 });
    }
    setVolumeDraft(null);
  }

  return (
    <header className={styles.header}>
      <div className={styles.transport}>
        <button onClick={() => void post("playback/prev")} title="Previous">
          <Icon name="prev" />
        </button>
        <button onClick={togglePlay} title="Play/Pause">
          <Icon name={state?.playing ? "pause" : "play"} />
        </button>
        <button onClick={() => void post("playback/stop")} title="Stop">
          <Icon name="stop" />
        </button>
        <button onClick={() => void post("playback/next")} title="Next">
          <Icon name="next" />
        </button>
        <button
          className={cx(shuffle && styles.active)}
          onClick={() => void post("playback/shuffle", { enabled: !shuffle })}
          title="Shuffle"
        >
          <Icon name="shuffle" />
        </button>
        <button
          className={cx(repeat !== "off" && styles.active)}
          onClick={() => void post("playback/repeat", { mode: NEXT_REPEAT[repeat] })}
          title="Repeat"
        >
          <Icon name={repeat === "one" ? "repeatOne" : "repeat"} />
        </button>
      </div>
      {track ? (
        <div className={styles.nowPlaying}>
          <Cover key={coverUrl(track)} src={coverUrl(track)} />
          <span className={styles.npTitle}>{track.title}</span>
          <span className={styles.npDim}>{track.artist}</span>
          {track.album && <span className={styles.npDim}>{track.album}</span>}
          <button
            className={cx(styles.keep, track.kept && styles.kept)}
            onClick={() => void keepNow()}
            disabled={track.kept}
            title={track.kept ? "Kept" : "Keep (k)"}
          >
            <Icon name={track.kept ? "kept" : "keep"} />
          </button>
        </div>
      ) : (
        <div className={cx(styles.nowPlaying, styles.npDim)}>Nothing playing</div>
      )}
      <div className={styles.seekBar}>
        <span className={styles.time}>{fmtDur(Math.floor(position))}</span>
        <input
          type="range"
          min="0"
          max="1000"
          value={seekValue}
          onChange={(e) => setSeekDraft(Number(e.currentTarget.value))}
          onPointerUp={commitSeek}
          onKeyUp={commitSeek}
        />
        <span className={styles.time}>{fmtDur(Math.floor(duration))}</span>
      </div>
      <div className={styles.controlsRight}>
        <input
          type="range"
          className={styles.volume}
          min="0"
          max="100"
          value={volumeDraft ?? Math.round((state?.volume ?? 1) * 100)}
          onChange={(e) => setVolumeDraft(Number(e.currentTarget.value))}
          onPointerUp={commitVolume}
          onKeyUp={commitVolume}
          title="Volume"
        />
      </div>
    </header>
  );
}
