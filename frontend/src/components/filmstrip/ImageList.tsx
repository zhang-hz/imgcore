import { useRef, useMemo, useCallback, useState, useEffect } from 'react';
import { makeStyles, Spinner, Button, tokens } from '@fluentui/react-components';
import { useAppStore } from '../../stores/useAppStore';
import { useFilmstripStore } from '../../stores/useFilmstripStore';
import { ImageCard } from './ImageCard';

const ITEM_HEIGHT = 52; // 48px card + 4px margin
const OVERSCAN = 5;

const useStyles = makeStyles({
  container: {
    flex: 1,
    overflow: 'auto',
    padding: '4px 0',
  },
  list: {
    position: 'relative',
    width: '100%',
  },
  skeleton: {
    display: 'flex',
    gap: '8px',
    padding: '6px 8px',
    alignItems: 'center',
  },
  empty: {
    display: 'flex',
    flexDirection: 'column',
    alignItems: 'center',
    justifyContent: 'center',
    padding: '24px 16px',
    textAlign: 'center',
    color: '#505050',
    fontSize: '11px',
    lineHeight: 1.6,
    height: '100%',
    minHeight: '120px',
  },
  centerMessage: {
    display: 'flex',
    flexDirection: 'column',
    alignItems: 'center',
    justifyContent: 'center',
    gap: tokens.spacingVerticalM,
    padding: tokens.spacingVerticalXXL,
    color: tokens.colorNeutralForeground2,
    fontSize: tokens.fontSizeBase200,
  },
  emptyIcon: {
    fontSize: '24px',
    marginBottom: '8px',
  },
});

export function ImageList() {
  const styles = useStyles();
  const containerRef = useRef<HTMLDivElement>(null);
  const files = useAppStore((s) => s.files);
  const selectedFileId = useAppStore((s) => s.selectedFileId);
  const selectedFileIds = useAppStore((s) => s.selectedFileIds);
  const sortBy = useFilmstripStore((s) => s.sortBy);
  const backendStatus = useAppStore((s) => s.backendStatus);
  const pingBackend = useAppStore((s) => s.pingBackend);
  const sortOrder = useFilmstripStore((s) => s.sortOrder);
  const filterText = useFilmstripStore((s) => s.filterText);
  const filterType = useFilmstripStore((s) => s.filterType);
  const activeGroupId = useFilmstripStore((s) => s.activeGroupId);
  const groups = useFilmstripStore((s) => s.groups);
  const loadThumbnails = useFilmstripStore((s) => s.loadThumbnails);
  const [scrollTop, setScrollTop] = useState(0);

  // Filter + sort files
  const sortedFiles = useMemo(() => {
    let filtered = [...files];

    // Group filter
    if (activeGroupId) {
      const group = groups.find((g) => g.id === activeGroupId);
      if (group) {
        const groupFileIds = new Set(group.file_ids);
        filtered = filtered.filter((f) => groupFileIds.has(f.id));
      }
    }

    // Text filter (uses V2 filterText)
    if (filterText) {
      const q = filterText.toLowerCase();
      filtered = filtered.filter((f) => f.path.toLowerCase().includes(q));
    }

    // Type filter
    if (filterType !== 'all') {
      filtered = filtered.filter((f) => {
        const ext = f.path.split('.').pop()?.toLowerCase() ?? '';
        if (filterType === 'raw') return ['arw', 'cr2', 'cr3', 'nef', 'raf', 'dng', 'orf'].includes(ext);
        if (filterType === 'image') return ['jpg', 'jpeg', 'png', 'tiff', 'tif', 'webp', 'avif', 'heic', 'jxl'].includes(ext);
        return true;
      });
    }

    // Sort
    filtered.sort((a, b) => {
      let cmp = 0;
      switch (sortBy) {
        case 'name': cmp = a.path.localeCompare(b.path); break;
        case 'date': cmp = (b.mtime ?? 0) - (a.mtime ?? 0); break;
        case 'rating': cmp = (b.rating ?? 0) - (a.rating ?? 0); break;
        case 'size': cmp = b.size - a.size; break;
      }
      return sortOrder === 'asc' ? cmp : -cmp;
    });

    return filtered;
  }, [files, sortBy, sortOrder, filterText, filterType, activeGroupId, groups]);

  // Load thumbnails for visible files
  useEffect(() => {
    const container = containerRef.current;
    if (!container || sortedFiles.length === 0) return;

    const top = Math.floor(scrollTop / ITEM_HEIGHT);
    const bottom = Math.min(
      top + Math.ceil(container.clientHeight / ITEM_HEIGHT) + OVERSCAN,
      sortedFiles.length,
    );

    const visibleIds = sortedFiles.slice(top, bottom).map((f) => f.id);
    const store = useFilmstripStore.getState();
    const missingIds = visibleIds.filter((id) => !store.thumbnailEntries.has(id));

    if (missingIds.length > 0) {
      loadThumbnails(missingIds, 'small');
    }
  }, [sortedFiles, scrollTop, loadThumbnails]);

  // Retry loading missing thumbnails every 30s
  useEffect(() => {
    const timer = setInterval(() => {
      const state = useFilmstripStore.getState();
      // Get visible file IDs (from current filtered list)
      const ids = sortedFiles.map(f => f.id);
      const missingIds = ids.filter(id => !state.thumbnailEntries.has(id));
      if (missingIds.length > 0) {
        state.loadThumbnails(missingIds, 'small');
      }
    }, 30000);
    return () => clearInterval(timer);
  }, [sortedFiles]);

  const containerHeight = containerRef.current?.clientHeight ?? 400;
  const totalHeight = sortedFiles.length * ITEM_HEIGHT;
  const startIndex = Math.floor(scrollTop / ITEM_HEIGHT);
  const startOffset = startIndex * ITEM_HEIGHT;
  const visibleCount = Math.ceil(containerHeight / ITEM_HEIGHT) + OVERSCAN;

  const handleScroll = useCallback(() => {
    if (containerRef.current) {
      setScrollTop(containerRef.current.scrollTop);
    }
  }, []);

  if (backendStatus === 'connecting' && files.length === 0) {
    return (
      <div className={styles.container} data-testid="filmstrip-loading">
        <div className={styles.centerMessage}>
          <Spinner size="small" />
          <span>Connecting to backend...</span>
        </div>
      </div>
    );
  }

  if (backendStatus === 'disconnected' && files.length === 0) {
    return (
      <div className={styles.container} data-testid="filmstrip-error">
        <div className={styles.centerMessage}>
          <span>Cannot connect to backend</span>
          <Button size="small" appearance="primary"
            onClick={() => pingBackend()}
            data-testid="filmstrip-retry">
            Retry
          </Button>
        </div>
      </div>
    );
  }

  if (sortedFiles.length === 0) {
    return (
      <div className={styles.container} data-testid="filmstrip-list-empty">
        <div className={styles.empty}>
          <div className={styles.emptyIcon}>&#128194;</div>
          <div>Import images to get started</div>
          <div style={{ fontSize: '9px', marginTop: '4px', color: '#6e6e6e' }}>
            Click Import or drag files here
          </div>
        </div>
      </div>
    );
  }

  return (
    <div className={styles.container} ref={containerRef} onScroll={handleScroll} data-testid="filmstrip-list">
      <div className={styles.list} style={{ height: totalHeight }}>
        <div style={{ transform: `translateY(${startOffset}px)` }}>
          {sortedFiles.slice(startIndex, startIndex + visibleCount).map((file) => {
            return (
              <div key={file.id} style={{ height: ITEM_HEIGHT }}>
                <ImageCard
                  file={file}
                  selected={file.id === selectedFileId}
                  multiSelected={selectedFileIds.has(file.id) && file.id !== selectedFileId}
                />
              </div>
            );
          })}
        </div>
      </div>
    </div>
  );
}
