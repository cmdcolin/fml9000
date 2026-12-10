import { useEffect, useState } from "react";
import { useStore } from "./state";
import { get, post } from "./api";
import { videoThumbnailUrl } from "./util";
import type { Tape } from "./types";
import styles from "./Shelf.module.css";

export function Shelf({ onPlay }: { onPlay: (id: number) => void }) {
  const refreshCount = useStore((s) => s.youtubeRefreshCount);
  const playing = useStore((s) => s.playback?.radio.video_id);
  const [tapes, setTapes] = useState<Tape[]>([]);

  useEffect(() => {
    void get<Tape[]>("shelf").then(setTapes);
  }, [refreshCount, playing]);

  const waiting = tapes.filter((t) => t.video_id !== playing);

  async function clear() {
    await post("shelf/clear", { up_to: Math.max(...tapes.map((t) => t.id)) });
    setTapes([]);
  }

  return (
    waiting.length > 0 && (
      <section className={styles.shelf}>
        <div className={styles.heading}>
          <span>New tapes · {waiting.length}</span>
          <button className={styles.done} onClick={() => void clear()}>
            Done with these
          </button>
        </div>
        <div className={styles.tapes}>
          {waiting.map((tape) => (
            <button
              key={tape.id}
              className={styles.tape}
              title={`${tape.title}\n${tape.channel}`}
              onClick={() => onPlay(tape.id)}
            >
              <img className={styles.thumb} loading="lazy" src={videoThumbnailUrl(tape.video_id)} />
              <span className={styles.name}>{tape.title}</span>
              <span className={styles.channel}>{tape.channel}</span>
            </button>
          ))}
        </div>
      </section>
    )
  );
}
