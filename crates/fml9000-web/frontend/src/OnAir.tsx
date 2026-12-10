import { useEffect, useState } from "react";
import { useStore } from "./state";
import { get } from "./api";
import { coverUrl, cx, fmtDur, fmtHours, timeAgo } from "./util";
import type { LogData, LogEntry, Week } from "./types";
import styles from "./OnAir.module.css";

function outcome(entry: LogEntry) {
  const heardOut =
    entry.ending === "finished" ||
    (entry.duration_secs != null && entry.heard_secs >= entry.duration_secs * 0.8);
  return entry.kept
    ? { label: "kept", className: styles.kept }
    : heardOut
      ? { label: "heard out", className: styles.heard }
      : entry.ending === "sampled"
        ? { label: "tasted", className: styles.skipped }
        : entry.ending === "skipped"
          ? {
              label: `skipped at ${fmtDur(Math.floor(entry.heard_secs))}`,
              className: styles.skipped,
            }
          : { label: "stopped", className: styles.skipped };
}

function listOf(names: string[], total: number) {
  const more = total - names.length;
  return more > 0 ? `${names.join(", ")} +${more}` : names.join(", ");
}

function WeekStrip({ week }: { week: Week }) {
  return (
    <section className={styles.week}>
      <div className={styles.heading}>This week</div>
      <div className={styles.stats}>
        <div>
          <strong>{fmtHours(week.listened_secs)}</strong>
          <span>listened</span>
        </div>
        <div>
          <strong>{week.listens}</strong>
          <span>tracks</span>
        </div>
        <div>
          <strong>{week.streak_days}</strong>
          <span>day streak</span>
        </div>
      </div>
      {week.first_listens > 0 && (
        <p className={styles.line}>
          <span className={styles.dim}>First listens </span>
          {listOf(week.new_artists, week.first_listens)}
        </p>
      )}
      {week.top_artists.length > 0 && (
        <p className={styles.line}>
          <span className={styles.dim}>Most played </span>
          {week.top_artists.join(", ")}
        </p>
      )}
    </section>
  );
}

function Thumb({ entry }: { entry: LogEntry }) {
  const [failed, setFailed] = useState(false);
  const src = coverUrl(entry);
  return src && !failed ? (
    <img className={styles.thumb} loading="lazy" src={src} onError={() => setFailed(true)} />
  ) : (
    <div className={styles.thumb}>{"♫"}</div>
  );
}

export function OnAir({ onPlay }: { onPlay: (entry: LogEntry) => void }) {
  const listenCount = useStore((s) => s.listenCount);
  const [log, setLog] = useState<LogData | null>(null);

  useEffect(() => {
    void get<LogData>("log").then(setLog);
  }, [listenCount]);

  return (
    log && (
      <aside className={styles.onAir}>
        <WeekStrip week={log.week} />
        <div className={styles.heading}>On air earlier</div>
        {log.recent.length === 0 ? (
          <p className={styles.empty}>
            Nothing yet. What you hear shows up here, and the radio learns from what you skip,
            finish and keep.
          </p>
        ) : (
          <ol className={styles.list}>
            {log.recent.map((entry) => {
              const { label, className } = outcome(entry);
              return (
                <li key={entry.started_at}>
                  <button
                    className={styles.entry}
                    onClick={() => onPlay(entry)}
                    title={`Play “${entry.title}” again`}
                  >
                    <Thumb entry={entry} />
                    <span className={styles.text}>
                      <span className={styles.title}>{entry.title}</span>
                      <span className={styles.dim}>
                        {entry.artist} · {timeAgo(entry.started_at)}
                      </span>
                    </span>
                    <span className={cx(styles.badge, className)}>{label}</span>
                  </button>
                </li>
              );
            })}
          </ol>
        )}
      </aside>
    )
  );
}
