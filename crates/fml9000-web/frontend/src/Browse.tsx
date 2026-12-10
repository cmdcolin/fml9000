import { useEffect, useState } from "react";
import type { AlbumItem, Source, TrackItem } from "./types";
import { useStore } from "./state";
import { get, loadItems, playFrom } from "./api";
import { coverUrl, cx, fmtDur, thumbnailUrl, touchScreen } from "./util";
import styles from "./Browse.module.css";

const PAGE_SIZE = 200;
const ALBUM_SOURCES = ["all-tracks", "all-media"];

interface AlbumDetail {
  album: AlbumItem;
  source: Source;
  tracks: TrackItem[];
}

function itemTooltip(item: TrackItem) {
  return [
    item.t,
    item.ar,
    item.al,
    item.g,
    item.d ? fmtDur(item.d) : undefined,
    item.pc > 0 ? `${item.pc} play${item.pc === 1 ? "" : "s"}` : undefined,
    item.lp ? `Last played: ${item.lp}` : undefined,
  ]
    .filter(Boolean)
    .join("\n");
}

export function Browse() {
  const tracks = useStore((s) => s.tracks);
  const trackSources = useStore((s) => s.trackSources);
  const isAlbumView = useStore((s) => s.sources.every((id) => ALBUM_SOURCES.includes(id)));
  const [query, setQuery] = useState("");
  const [detail, setDetail] = useState<AlbumDetail | null>(null);
  const [visibleCount, setVisibleCount] = useState(PAGE_SIZE);
  const [albums, setAlbums] = useState<AlbumItem[]>([]);
  const playingFile = useStore((s) => s.playback?.current_track?.f);
  const playingVideo = useStore((s) => s.playback?.current_track?.video_db_id);
  const playingAlbum = useStore((s) => s.playback?.current_track?.album);
  const playingArtist = useStore((s) => s.playback?.current_track?.artist);
  const isPlaying = (item: TrackItem) =>
    item.f ? item.f === playingFile : item.video_db_id != null && item.video_db_id === playingVideo;

  useEffect(() => {
    void get<AlbumItem[]>("albums").then(setAlbums);
  }, []);

  const q = query.toLowerCase();
  const filteredAlbums = albums.filter(
    (a) => a.album.toLowerCase().includes(q) || a.artist.toLowerCase().includes(q),
  );
  const filteredItems = tracks
    .map((item, index) => ({ item, index }))
    .filter(
      ({ item }) =>
        !q || [item.t, item.ar, item.al].some((field) => field?.toLowerCase().includes(q)),
    );
  const totalCount = isAlbumView ? filteredAlbums.length : filteredItems.length;
  const firstTrack = detail?.tracks[0];

  async function openAlbum(album: AlbumItem) {
    const source: Source = { kind: "album", artist: album.artist, album: album.album };
    setDetail({ album, source, tracks: await loadItems(source) });
  }

  return (
    <div className={styles.container}>
      {detail ? (
        <div className={styles.detail}>
          <button className={styles.backBtn} onClick={() => setDetail(null)}>
            &larr; Back
          </button>
          <div className={styles.detailHeader}>
            <img
              className={styles.detailArt}
              src={thumbnailUrl(detail.album.representative_filename)}
            />
            <div>
              <div className={styles.detailTitle}>{detail.album.album}</div>
              <div className={styles.detailArtist}>{detail.album.artist}</div>
              {firstTrack && (
                <button
                  className={styles.playAlbum}
                  onClick={() => void playFrom([detail.source], firstTrack, 0)}
                >
                  Play album
                </button>
              )}
            </div>
          </div>
          {detail.tracks.map((t, i) => (
            <div
              key={t.f ?? i}
              className={cx(styles.detailRow, isPlaying(t) && styles.playing)}
              onClick={() => touchScreen && void playFrom([detail.source], t, i)}
              onDoubleClick={() => void playFrom([detail.source], t, i)}
            >
              <span className={styles.detailNum}>{t.tr ?? i + 1}</span>
              <span>{t.t}</span>
              <span className={styles.detailDur}>{fmtDur(t.d)}</span>
            </div>
          ))}
        </div>
      ) : (
        <>
          <input
            type="text"
            className={styles.search}
            placeholder="Search..."
            value={query}
            onChange={(e) => {
              setQuery(e.currentTarget.value);
              setVisibleCount(PAGE_SIZE);
            }}
          />
          <div className={styles.grid}>
            {isAlbumView
              ? filteredAlbums
                  .slice(0, visibleCount)
                  .map((album) => (
                    <BrowseCard
                      key={album.representative_filename}
                      imgSrc={thumbnailUrl(album.representative_filename)}
                      title={album.album}
                      subtitle={album.artist}
                      tooltip={`${album.album}\n${album.artist}`}
                      playing={album.album === playingAlbum && album.artist === playingArtist}
                      onClick={() => void openAlbum(album)}
                    />
                  ))
              : filteredItems.slice(0, visibleCount).map(({ item, index }, position) => (
                  <BrowseCard
                    key={index}
                    imgSrc={coverUrl(item)}
                    title={item.t ?? "Unknown"}
                    subtitle={item.ar ?? ""}
                    tooltip={itemTooltip(item)}
                    playing={isPlaying(item)}
                    onDoubleClick={() =>
                      void playFrom(
                        trackSources,
                        item,
                        position,
                        filteredItems.map((found) => found.index),
                      )
                    }
                  />
                ))}
          </div>
          {visibleCount < totalCount && (
            <div className={styles.showMore}>
              <button
                className={styles.showMoreBtn}
                onClick={() => setVisibleCount(visibleCount + PAGE_SIZE)}
              >
                Show more ({totalCount - visibleCount} remaining)
              </button>
            </div>
          )}
        </>
      )}
    </div>
  );
}

function BrowseCard({
  imgSrc,
  title,
  subtitle,
  tooltip,
  playing,
  onClick,
  onDoubleClick,
}: {
  imgSrc?: string;
  title: string;
  subtitle: string;
  tooltip: string;
  playing: boolean;
  onClick?: () => void;
  onDoubleClick?: () => void;
}) {
  const [failed, setFailed] = useState(false);
  return (
    <div
      className={cx(styles.card, playing && styles.playing)}
      onClick={onClick ?? (touchScreen ? onDoubleClick : undefined)}
      onDoubleClick={onDoubleClick}
      title={tooltip}
    >
      <div className={styles.imgWrap}>
        {imgSrc && !failed ? (
          <img
            className={styles.cardImg}
            loading="lazy"
            src={imgSrc}
            onError={() => setFailed(true)}
          />
        ) : (
          <div className={styles.placeholder}>{"♫"}</div>
        )}
      </div>
      <div className={styles.cardInfo}>
        <div className={styles.cardTitle}>{title}</div>
        <div className={styles.cardArtist}>{subtitle}</div>
      </div>
    </div>
  );
}
