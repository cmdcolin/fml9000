import { useEffect, useState } from "react";
import type { NavItem, SidebarData, Source } from "./types";
import { useStore } from "./state";
import { get, post, del, put, loadItems } from "./api";
import { cx, showContextMenu, updateUrlParams } from "./util";
import { showInputDialog } from "./InputDialog";
import styles from "./Sidebar.module.css";

function navSource(item: NavItem): Source[] {
  return item.kind === "auto"
    ? [{ kind: "auto", id: item.id }]
    : item.db_id == null
      ? []
      : item.kind === "playlist"
        ? [{ kind: "playlist", id: item.db_id }]
        : item.kind === "channel"
          ? [{ kind: "channel", id: item.db_id }]
          : [];
}

async function loadSources(data: SidebarData, sources: string[]) {
  const all = [...data.auto_playlists, ...data.user_playlists, ...data.youtube_channels];
  const picked = all.filter((i) => sources.includes(i.id)).flatMap(navSource);
  if (picked.length > 0) {
    const results = await Promise.all(picked.map(loadItems));
    if (useStore.getState().sources === sources) {
      useStore.setState({ tracks: results.flat(), trackSources: picked });
    }
  }
}

export function Sidebar() {
  const sources = useStore((s) => s.sources);
  const refreshCount = useStore((s) => s.youtubeRefreshCount);
  const [data, setData] = useState<SidebarData | null>(null);
  const [multiSelect, setMultiSelect] = useState(sources.length > 1);
  const [open, setOpen] = useState(false);

  async function refetch() {
    const next = await get<SidebarData>("sidebar");
    setData(next);
  }

  useEffect(() => {
    void get<SidebarData>("sidebar").then((next) => {
      setData(next);
      return loadSources(next, useStore.getState().sources);
    });
  }, []);

  useEffect(() => {
    if (refreshCount > 0) {
      void get<SidebarData>("sidebar").then(setData);
    }
  }, [refreshCount]);

  function select(next: string[]) {
    useStore.setState({ sources: next });
    updateUrlParams({ source: next.join(",") });
    if (data) {
      void loadSources(data, next);
    }
  }

  const sectionProps = {
    multiSelect,
    selected: sources,
    onSelect: (item: NavItem) => {
      setOpen(false);
      select([item.id]);
    },
    onToggle: (item: NavItem, checked: boolean) =>
      select(checked ? [...sources, item.id] : sources.filter((id) => id !== item.id)),
  };

  return (
    <nav className={styles.sidebar}>
      <button className={styles.sourcesToggle} onClick={() => setOpen(!open)}>
        {data
          ? [...data.auto_playlists, ...data.user_playlists, ...data.youtube_channels]
              .filter((item) => sources.includes(item.id))
              .map((item) => item.label)
              .join(", ") || "Choose what to list"
          : "Loading..."}
        <span>{open ? "▴" : "▾"}</span>
      </button>
      <div className={cx(styles.sections, open && styles.open)}>
        <div className={styles.toolbar}>
          <button
            className={cx(styles.toolbarBtn, multiSelect && styles.toolbarBtnActive)}
            onClick={() => setMultiSelect(!multiSelect)}
            title="Toggle multi-select"
          >
            {"☑"}
          </button>
        </div>
        {data ? (
          <>
            <Section title="Auto Playlists" items={data.auto_playlists} {...sectionProps} />
            <Section
              title="Playlists"
              items={data.user_playlists}
              {...sectionProps}
              onAdd={async () => {
                const name = await showInputDialog({
                  title: "New Playlist",
                  placeholder: "Playlist name",
                });
                if (name) {
                  await post("playlists", { name });
                  await refetch();
                }
              }}
              onContext={(e, item) =>
                showContextMenu(e, [
                  {
                    label: "Rename",
                    action: async () => {
                      const name = await showInputDialog({
                        title: "Rename Playlist",
                        placeholder: "New name",
                        defaultValue: item.label,
                      });
                      if (name && item.db_id != null) {
                        await put(`playlists/${item.db_id}`, { name });
                        await refetch();
                      }
                    },
                  },
                  {
                    label: "Delete",
                    danger: true,
                    action: async () => {
                      if (confirm(`Delete "${item.label}"?`) && item.db_id != null) {
                        await del(`playlists/${item.db_id}`);
                        await refetch();
                      }
                    },
                  },
                ])
              }
            />
            <Section
              title="YouTube"
              items={data.youtube_channels}
              {...sectionProps}
              onAdd={async () => {
                const url = await showInputDialog({
                  title: "Add YouTube Channel",
                  placeholder: "URL or @handle",
                });
                if (url) {
                  await post("youtube/channels", { url });
                  await refetch();
                }
              }}
              onContext={(e, item) =>
                showContextMenu(e, [
                  {
                    label: "Delete",
                    danger: true,
                    action: async () => {
                      if (confirm(`Delete "${item.label}"?`) && item.db_id != null) {
                        await del(`youtube/channels/${item.db_id}`);
                        await refetch();
                      }
                    },
                  },
                ])
              }
            />
          </>
        ) : (
          <div className={styles.loading}>Loading...</div>
        )}
      </div>
    </nav>
  );
}

interface SectionProps {
  title: string;
  items: NavItem[];
  multiSelect: boolean;
  selected: string[];
  onSelect: (item: NavItem) => void;
  onToggle: (item: NavItem, checked: boolean) => void;
  onAdd?: () => void;
  onContext?: (e: MouseEvent, item: NavItem) => void;
}

function Section({
  title,
  items,
  multiSelect,
  selected,
  onSelect,
  onToggle,
  onAdd,
  onContext,
}: SectionProps) {
  return (
    <div className={styles.section}>
      <div className={styles.sectionHeader}>
        {title}
        {onAdd && (
          <button className={styles.addBtn} onClick={onAdd}>
            +
          </button>
        )}
      </div>
      {items.map((item) => {
        const className = cx(styles.item, selected.includes(item.id) && styles.itemActive);
        const onContextMenu = (e: React.MouseEvent) => {
          if (onContext) {
            e.preventDefault();
            onContext(e.nativeEvent, item);
          }
        };
        const content = (
          <>
            <span className={styles.itemLabel}>{item.label}</span>
            {!!item.new_count && <span className={styles.badge}>{item.new_count}</span>}
          </>
        );
        return multiSelect ? (
          <label key={item.id} className={className} onContextMenu={onContextMenu}>
            <input
              type="checkbox"
              className={styles.checkbox}
              checked={selected.includes(item.id)}
              onChange={(e) => onToggle(item, e.currentTarget.checked)}
            />
            {content}
          </label>
        ) : (
          <div
            key={item.id}
            className={className}
            onClick={() => onSelect(item)}
            onContextMenu={onContextMenu}
          >
            {content}
          </div>
        );
      })}
    </div>
  );
}
