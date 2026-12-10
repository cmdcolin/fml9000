export function fmtDur(secs: number | null | undefined) {
  if (secs == null) return "?:??";
  const m = Math.floor(secs / 60);
  const s = secs % 60;
  return `${m}:${s < 10 ? "0" : ""}${s}`;
}

export const touchScreen = matchMedia("(pointer: coarse)").matches;

export function fmtHours(secs: number) {
  const minutes = Math.round(secs / 60);
  return minutes < 60 ? `${minutes}m` : `${Math.floor(minutes / 60)}h ${minutes % 60}m`;
}

export function timeAgo(iso: string, now = Date.now()) {
  const minutes = Math.floor((now - Date.parse(iso)) / 60_000);
  return minutes < 1
    ? "just now"
    : minutes < 60
      ? `${minutes} min ago`
      : minutes < 24 * 60
        ? `${Math.floor(minutes / 60)} h ago`
        : minutes < 48 * 60
          ? "yesterday"
          : `${Math.floor(minutes / (24 * 60))} days ago`;
}

export function cx(...names: (string | false | undefined)[]) {
  return names.filter(Boolean).join(" ");
}

export function thumbnailUrl(filename: string) {
  return `/api/thumbnails?key=${encodeURIComponent(filename)}`;
}

export function videoThumbnailUrl(videoId: string) {
  return `https://i.ytimg.com/vi/${videoId}/hqdefault.jpg`;
}

export function coverUrl(item: { f?: string | null; video_id?: string | null }) {
  return item.video_id
    ? videoThumbnailUrl(item.video_id)
    : item.f
      ? thumbnailUrl(item.f)
      : undefined;
}

export function updateUrlParams(updates: Record<string, string>) {
  const params = new URLSearchParams(location.search);
  for (const [k, v] of Object.entries(updates)) {
    params.set(k, v);
  }
  history.replaceState(null, "", `?${params.toString()}`);
}

export interface MenuItem {
  label: string;
  action: () => void;
  danger?: boolean;
}

export function showContextMenu(event: MouseEvent, items: MenuItem[]) {
  const existing = document.querySelector(".context-menu");
  if (existing) existing.remove();

  const menu = document.createElement("div");
  menu.className = "context-menu";
  menu.style.left = event.pageX + "px";
  menu.style.top = event.pageY + "px";

  for (const item of items) {
    const el = document.createElement("div");
    el.className = "context-menu-item" + (item.danger ? " danger" : "");
    el.textContent = item.label;
    el.addEventListener("click", () => {
      menu.remove();
      item.action();
    });
    menu.appendChild(el);
  }

  document.body.appendChild(menu);
  const dismiss = (e: Event) => {
    if (!menu.contains(e.target as Node)) {
      menu.remove();
      document.removeEventListener("click", dismiss);
    }
  };
  setTimeout(() => document.addEventListener("click", dismiss), 0);
}
