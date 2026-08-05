import { makeStyles } from '@fluentui/react-components';
import { useAppStore } from '../../stores/useAppStore';
import { useFilmstripStore } from '../../stores/useFilmstripStore';
import type { FileEntry } from '../../types/image';
import { Skeleton } from '../shared/Skeleton';

interface GalleryCardProps {
  file: FileEntry;
  selected: boolean;
}

const useStyles = makeStyles({
  card: {
    aspectRatio: '16 / 10',
    borderRadius: 'var(--radiusLarge)',
    overflow: 'hidden',
    cursor: 'pointer',
    position: 'relative',
    background: 'var(--neutralBg2)',
    border: '2px solid transparent',
    ':hover': {
      border: '2px solid var(--neutralStroke2)',
    },
  },
  selected: {
    border: '2px solid var(--brandFg1)',
    boxShadow: '0 0 0 2px rgba(71, 158, 245, 0.2)',
  },
  img: {
    width: '100%',
    height: '100%',
    objectFit: 'cover',
  },
  overlay: {
    position: 'absolute',
    bottom: 0,
    left: 0,
    right: 0,
    padding: '4px 8px',
    background: 'linear-gradient(transparent, rgba(0,0,0,0.7))',
    fontSize: '9px',
    color: 'var(--neutralFg1)',
    whiteSpace: 'nowrap',
    overflow: 'hidden',
    textOverflow: 'ellipsis',
  },
  rating: {
    position: 'absolute',
    top: '4px',
    right: '4px',
    fontSize: '8px',
    color: 'var(--warningFg)',
  },
});

export function GalleryCard({ file, selected }: GalleryCardProps) {
  const styles = useStyles();
  const thumbnail = useFilmstripStore((s) => s.thumbnailEntries.get(file.id));
  const removeThumbnailEntry = useFilmstripStore((s) => s.removeThumbnailEntry);
  const selectFile = useAppStore((s) => s.selectFile);

  return (
    <div
      className={`${styles.card} ${selected ? styles.selected : ''}`}
      onClick={(e) => {
        const multi = e.ctrlKey || e.metaKey;
        selectFile(file.id, multi);
      }}
      data-testid="gallery-card"
    >
      {thumbnail ? (
        <img
          className={styles.img}
          src={thumbnail.image_url}
          alt=""
          onError={() => {
            // 缩略图加载失败：清条目触发重试拉取，避免永远显示破图
            console.warn(`[GalleryCard] thumbnail load failed for ${file.id}`);
            removeThumbnailEntry(file.id);
          }}
        />
      ) : (
        <Skeleton width="100%" height="100%" />
      )}
      <div className={styles.overlay}>{file.path.split('/').pop()}</div>
      {file.rating != null && file.rating > 0 && (
        <div className={styles.rating}>{'★'.repeat(file.rating)}</div>
      )}
    </div>
  );
}
