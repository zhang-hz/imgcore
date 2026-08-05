import { useState, useCallback } from 'react';
import { makeStyles } from '@fluentui/react-components';
import { useAppStore } from '../../stores/useAppStore';
import { useFilmstripStore } from '../../stores/useFilmstripStore';
import { filesApi } from '../../api/files';
import { Skeleton } from '../shared/Skeleton';
import { ContextMenu, type ContextMenuItem } from '../shared/ContextMenu';
import type { FileEntry } from '../../types/image';

interface ImageCardProps {
  file: FileEntry;
  selected: boolean;
  multiSelected: boolean;
}

const useStyles = makeStyles({
  card: {
    display: 'flex',
    gap: '8px',
    padding: '6px 8px',
    borderRadius: '8px',
    cursor: 'pointer',
    position: 'relative',
    ':hover': {
      background: 'var(--neutralBg3)',
    },
  },
  cardSelected: {
    background: 'color-mix(in srgb, var(--brandFg1) 6%, transparent)',
    border: '1px solid var(--brandFg1)',
  },
  cardMulti: {
    border: '1px dashed var(--brandFg1)',
  },
  thumbnail: {
    width: '52px',
    height: '36px',
    borderRadius: '4px',
    background: 'var(--neutralBg3)',
    flexShrink: 0,
    overflow: 'hidden',
    img: {
      width: '100%',
      height: '100%',
      objectFit: 'cover',
    },
  },
  info: {
    flex: 1,
    minWidth: 0,
    display: 'flex',
    flexDirection: 'column',
    gap: '1px',
  },
  fileName: {
    fontSize: '11px',
    fontWeight: 500,
    color: 'var(--neutralFg1)',
    whiteSpace: 'nowrap',
    overflow: 'hidden',
    textOverflow: 'ellipsis',
  },
  meta: {
    fontSize: '9px',
    color: 'var(--neutralFg4)',
    whiteSpace: 'nowrap',
    overflow: 'hidden',
    textOverflow: 'ellipsis',
  },
  fileSize: {
    fontSize: '9px',
    color: 'var(--neutralFg4)',
    flexShrink: 0,
    marginLeft: 'auto',
  },
  stars: {
    position: 'absolute',
    top: '2px',
    right: '4px',
    display: 'flex',
    gap: '1px',
  },
  star: {
    fontSize: '7px',
    cursor: 'pointer',
    color: 'var(--neutralFg4)',
    padding: '0',
    border: 'none',
    background: 'transparent',
    lineHeight: 1,
  },
  starActive: {
    color: 'var(--warningFg)',
  },
  tag: {
    display: 'inline-block',
    padding: '1px 4px',
    fontSize: '8px',
    color: 'var(--warningFg)',
    background: 'color-mix(in srgb, var(--warningFg) 8%, transparent)',
    borderRadius: '2px',
    marginTop: '1px',
    maxWidth: '80px',
    overflow: 'hidden',
    textOverflow: 'ellipsis',
    whiteSpace: 'nowrap',
  },
  overrideDot: {
    position: 'absolute',
    bottom: '6px',
    right: '8px',
    width: '8px',
    height: '8px',
    borderRadius: '50%',
    border: '1.5px solid var(--neutralStroke2)',
    background: 'transparent',
  },
  overrideActive: {
    background: 'var(--warningFg)',
    border: '1.5px solid var(--warningFg)',
  },
  overrideExpression: {
    background: 'var(--expressionFg)',
    border: '1.5px solid var(--expressionFg)',
  },
});

function formatFileSize(bytes: number): string {
  if (bytes < 1024) return `${bytes} B`;
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(0)} KB`;
  return `${(bytes / (1024 * 1024)).toFixed(0)} MB`;
}

export function ImageCard({ file, selected, multiSelected }: ImageCardProps) {
  const styles = useStyles();
  const thumbnail = useFilmstripStore((s) => s.thumbnailEntries.get(file.id));
  const removeThumbnailEntry = useFilmstripStore((s) => s.removeThumbnailEntry);
  const selectFile = useAppStore((s) => s.selectFile);
  const selectRange = useAppStore((s) => s.selectRange);
  const [showStars, setShowStars] = useState(false);
  const [contextMenu, setContextMenu] = useState<{ x: number; y: number } | null>(null);

  const handleClick = useCallback((e: React.MouseEvent) => {
    if (e.ctrlKey || e.metaKey) {
      selectFile(file.id, true);
    } else if (e.shiftKey) {
      const current = useAppStore.getState().selectedFileId;
      if (current) selectRange(current, file.id);
    } else {
      selectFile(file.id);
    }
  }, [file.id, selectFile, selectRange]);

  const handleContextMenu = useCallback((e: React.MouseEvent) => {
    e.preventDefault();
    setContextMenu({ x: e.clientX, y: e.clientY });
  }, []);

  const handleRating = useCallback(async (rating: number) => {
    try {
      await filesApi.setRating(file.id, rating);
    } catch { /* handled by Toast */ }
  }, [file.id]);

  const contextItems: ContextMenuItem[] = [
    // F03：Remove from Library 必须调后端（removeFilesById → filesApi.remove），
    // 仅改本地状态（removeFiles）重载后文件会复活
    { label: 'Remove from Library', icon: '🗑', action: () => { void useAppStore.getState().removeFilesById([file.id]); } },
    { type: 'separator' as const },
    {
      label: 'Add to Group',
      icon: '📁',
      action: async () => {
        const name = prompt('Group name:');
        if (name) {
          const store = useFilmstripStore.getState();
          const existing = store.groups.find(g => g.name === name);
          if (existing) {
            await store.addFilesToGroup(existing.id, [file.id]);
          } else {
            await store.createGroup(name);
            const created = useFilmstripStore.getState().groups.find(g => g.name === name);
            if (created) await store.addFilesToGroup(created.id, [file.id]);
          }
        }
      },
    },
    { type: 'separator' as const },
    {
      label: 'Set Rating',
      icon: '⭐',
      action: async () => {
        const input = prompt('Rating (1-5):');
        if (input) {
          const r = parseInt(input);
          if (r >= 1 && r <= 5) {
            try {
              await filesApi.setRating(file.id, r);
            } catch (err) {
              console.warn('[ImageCard] Set rating failed:', err);
            }
          }
        }
      },
    },
    { label: 'Set Tags', icon: '🏷', disabled: true },
  ];

  let cardClass = styles.card;
  if (selected) cardClass += ` ${styles.cardSelected}`;
  if (multiSelected) cardClass += ` ${styles.cardMulti}`;

  return (
    <>
      <div
        className={cardClass}
        onClick={handleClick}
        onContextMenu={handleContextMenu}
        onMouseEnter={() => setShowStars(true)}
        onMouseLeave={() => setShowStars(false)}
        data-testid="image-card"
      >
        <div className={styles.thumbnail}>
          {thumbnail
            ? <img
                src={thumbnail.image_url}
                alt={file.path.split('/').pop() ?? ''}
                onError={() => {
                  // 缩略图加载失败（如磁盘缓存被清）：清条目触发重试拉取，
                  // 避免永远显示破图
                  console.warn(`[ImageCard] thumbnail load failed for ${file.id}`);
                  removeThumbnailEntry(file.id);
                }}
              />
            : <Skeleton width={52} height={36} />
          }
        </div>

        <div className={styles.info}>
          <div className={styles.fileName}>{file.path.split('/').pop()}</div>
          <div className={styles.meta}>
            {file.image_info
              ? `${file.image_info.width}×${file.image_info.height}  ${file.image_info.format}`
              : 'Loading...'
            }
          </div>
          {file.tags && file.tags.length > 0 && (
            <span className={styles.tag}>{file.tags[0]}</span>
          )}
        </div>

        <div className={styles.fileSize}>{formatFileSize(file.size)}</div>

        {/* Stars — visible on hover */}
        {showStars && (
          <div className={styles.stars}>
            {[1, 2, 3, 4, 5].map((n) => (
              <button
                key={n}
                className={`${styles.star} ${(file.rating ?? 0) >= n ? styles.starActive : ''}`}
                onClick={(e) => { e.stopPropagation(); handleRating(n); }}
              >
                {'★'}
              </button>
            ))}
          </div>
        )}

        {/* OverrideDot */}
        {file.has_override && (
          <div className={`${styles.overrideDot} ${styles.overrideActive}`} />
        )}
      </div>

      {contextMenu && (
        <ContextMenu
          items={contextItems}
          position={contextMenu}
          onClose={() => setContextMenu(null)}
        />
      )}
    </>
  );
}
