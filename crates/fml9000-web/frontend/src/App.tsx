import { useStore } from "./state";
import { Player } from "./Player";
import { Sidebar } from "./Sidebar";
import { TrackTable } from "./TrackTable";
import { Browse } from "./Browse";
import { Radio } from "./Radio";
import { InputDialog } from "./InputDialog";
import { cx, updateUrlParams } from "./util";
import type { View } from "./types";
import styles from "./App.module.css";

const TABS: { view: View; label: string }[] = [
  { view: "radio", label: "Radio" },
  { view: "table", label: "List" },
  { view: "browse", label: "Browse" },
];

function switchView(view: View) {
  useStore.setState({ view });
  updateUrlParams({ view });
}

export function App() {
  const view = useStore((s) => s.view);
  const sources = useStore((s) => s.sources);

  return (
    <>
      <InputDialog />
      <Player />
      <div className={styles.body}>
        {view !== "radio" && <Sidebar />}
        <div className={styles.content}>
          <div className={styles.viewTabs}>
            {TABS.map((tab) => (
              <button
                key={tab.view}
                className={cx(styles.viewTab, view === tab.view && styles.viewTabActive)}
                onClick={() => switchView(tab.view)}
              >
                {tab.label}
              </button>
            ))}
          </div>
          <ErrorBar />
          <Notice />
          {view === "radio" ? (
            <Radio />
          ) : view === "table" ? (
            <TrackTable />
          ) : (
            <Browse key={sources.join(",")} />
          )}
        </div>
      </div>
    </>
  );
}

function Notice() {
  const notice = useStore((s) => s.notice);
  return (
    notice && (
      <div key={notice.id} className={styles.notice} role="status">
        {notice.text}
      </div>
    )
  );
}

function ErrorBar() {
  const error = useStore((s) => s.error);
  return (
    error && (
      <div className={styles.error} role="alert">
        <span>{error}</span>
        <button onClick={() => useStore.setState({ error: null })} title="Dismiss">
          {"✕"}
        </button>
      </div>
    )
  );
}
