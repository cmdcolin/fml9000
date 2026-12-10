import type { TrackItem } from "./types";
import { fmtDur } from "./util";
import styles from "./TrackTable.module.css";

const ROW_HEIGHT = 28;
const ROWS_PER_BLOCK = 50;

interface Column {
  key: keyof TrackItem;
  label: string;
  dim?: boolean;
  text?: (t: TrackItem) => string;
}

export const COLUMNS: Column[] = [
  { key: "t", label: "Title" },
  { key: "ar", label: "Artist" },
  { key: "al", label: "Album" },
  { key: "tr", label: "Track", dim: true },
  { key: "g", label: "Genre", dim: true },
  { key: "d", label: "Duration", dim: true, text: (t) => fmtDur(t.d) },
  { key: "pc", label: "Plays", dim: true, text: (t) => (t.pc ? String(t.pc) : "") },
  { key: "lp", label: "Last Played", dim: true },
];

const built = new WeakMap<TrackItem, HTMLDivElement>();

function buildRow(track: TrackItem) {
  const row = document.createElement("div");
  row.className = styles.row ?? "";
  for (const col of COLUMNS) {
    const cell = document.createElement("div");
    cell.className = (col.dim ? `${styles.cell} ${styles.cellDim}` : styles.cell) ?? "";
    cell.textContent = col.text ? col.text(track) : String(track[col.key] ?? "");
    row.append(cell);
  }
  built.set(track, row);
  return row;
}

export function renderRows(body: HTMLElement, tracks: TrackItem[], order: number[]) {
  const blocks = document.createDocumentFragment();
  for (let start = 0; start < order.length; start += ROWS_PER_BLOCK) {
    const indices = order.slice(start, start + ROWS_PER_BLOCK);
    const block = document.createElement("div");
    block.className = styles.block ?? "";
    block.style.setProperty(
      "contain-intrinsic-block-size",
      `auto ${indices.length * ROW_HEIGHT}px`,
    );
    for (const index of indices) {
      const track = tracks[index];
      if (track) {
        const row = built.get(track) ?? buildRow(track);
        row.dataset.index = String(index);
        block.append(row);
      }
    }
    blocks.append(block);
  }
  body.replaceChildren(blocks);
}
