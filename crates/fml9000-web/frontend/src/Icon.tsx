const REPEAT = "M4 12V9a2 2 0 012-2h14M17 4l3 3-3 3M20 12v3a2 2 0 01-2 2H4M7 14l-3 3 3 3";
const HEART =
  "M12 20s-7.5-4.6-7.5-10.2A4.3 4.3 0 0112 7.2a4.3 4.3 0 017.5 2.6C19.5 15.4 12 20 12 20z";

const ICONS = {
  prev: { d: "M5 5h2.5v14H5zM19 5v14L8.5 12z" },
  next: { d: "M16.5 5H19v14h-2.5zM5 5l10.5 7L5 19z" },
  play: { d: "M7 5l12 7-12 7z" },
  pause: { d: "M6 5h4v14H6zM14 5h4v14h-4z" },
  stop: { d: "M6 6h12v12H6z" },
  kept: { d: HEART },
  keep: { d: HEART, stroked: true },
  shuffle: {
    d: "M3 7h3c5 0 7 10 12 10h3M3 17h3c5 0 7-10 12-10h3M18 4l3 3-3 3M18 14l3 3-3 3",
    stroked: true,
  },
  repeat: { d: REPEAT, stroked: true },
  repeatOne: { d: `${REPEAT}M11 11l1.5-1v5`, stroked: true },
};

export function Icon({ name }: { name: keyof typeof ICONS }) {
  const icon: { d: string; stroked?: boolean } = ICONS[name];
  return (
    <svg width="18" height="18" viewBox="0 0 24 24" aria-hidden="true">
      {icon.stroked ? (
        <path
          d={icon.d}
          fill="none"
          stroke="currentColor"
          strokeWidth="2"
          strokeLinecap="round"
          strokeLinejoin="round"
        />
      ) : (
        <path d={icon.d} fill="currentColor" />
      )}
    </svg>
  );
}
