const FILLED = {
  prev: "M5 5h2.5v14H5zM19 5v14L8.5 12z",
  next: "M16.5 5H19v14h-2.5zM5 5l10.5 7L5 19z",
  play: "M7 5l12 7-12 7z",
  pause: "M6 5h4v14H6zM14 5h4v14h-4z",
  stop: "M6 6h12v12H6z",
};

const REPEAT = "M4 12V9a2 2 0 012-2h14M17 4l3 3-3 3M20 12v3a2 2 0 01-2 2H4M7 14l-3 3 3 3";

const STROKED = {
  shuffle: "M3 7h3c5 0 7 10 12 10h3M3 17h3c5 0 7-10 12-10h3M18 4l3 3-3 3M18 14l3 3-3 3",
  repeat: REPEAT,
  repeatOne: `${REPEAT}M11 11l1.5-1v5`,
};

export function Icon({ name }: { name: keyof typeof FILLED | keyof typeof STROKED }) {
  return (
    <svg width="18" height="18" viewBox="0 0 24 24" aria-hidden="true">
      {name === "shuffle" || name === "repeat" || name === "repeatOne" ? (
        <path
          d={STROKED[name]}
          fill="none"
          stroke="currentColor"
          strokeWidth="2"
          strokeLinecap="round"
          strokeLinejoin="round"
        />
      ) : (
        <path d={FILLED[name]} fill="currentColor" />
      )}
    </svg>
  );
}
