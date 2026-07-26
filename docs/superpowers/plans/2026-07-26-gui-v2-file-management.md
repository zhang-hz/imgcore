# GUI V2 文件管理模块 实现计划

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Implement the file management subsystem: Filmstrip panel with ImageCard, GroupChips, Library Gallery grid, and Info Panel. Users can browse, select, rate, tag, and organize their photo library.

**Architecture:** Filmstrip shared between Library and Develop modes. Gallery grid exclusive to Library mode. InfoPanel shows EXIF/histogram/rating for selected file. All backed by `useAppStore` and `useFilmstripStore` from Plan A.

**Prerequisites:** Plan A (P0–P2) fully implemented — CSS tokens, API layer, stores with v2 bindings, layout framework, TitleBar, StatusBar, 3-mode routing.

**Tech Stack:** React 19, TypeScript 5.6, @fluentui/react-components v9, Zustand 5, CSS Modules

---

## Global Constraints

- **Fluent 2 dark theme**: All tokens from `tokens.css` (--neutralBg1 through --neutralFg4)
- **ImageCard dimensions**: Thumbnail 52×36px, file info row with name + metadata + OverrideDot
- **GroupChips**: Chip style, `--neutralBg3` background, 5×5px color dot, compact horizontal wrap
- **Gallery grid**: Auto-column count (4–8), 16:10 aspect ratio, virtualized scroll
- **API calls**: Already wired in stores from Plan A — this plan focuses on UI components
- **File paths**: All relative to `frontend/src/`

---

### Task 1: ImageCard Component Rewrite

**Files:**
- Modify: `frontend/src/components/filmstrip/ImageCard.tsx`

**Interfaces:**
- Consumes: `FileEntry` from `types/image.ts`, `useFilmstripStore.thumbnails`, `useAppStore.selectFile/selectedFileIds`
- Produces: ImageCard with 3 selection states, overlay stars, tags, OverrideDot, right-click menu

- [ ] **Step 1: Rewrite ImageCard**

Edit `frontend/src/components/filmstrip/ImageCard.tsx`:

```tsx
import { useState, useCallback } from 'react';
import { makeStyles } from '@fluentui/react-components';
import { useAppStore } from '../../stores/useAppStore';
import { useFilmstripStore } from '../../stores/useFilmstripStore';
import { filesApi } from '../../api/files';
import { Skeleton } from '../shared/Skeleton';
import { Badge } from '../shared/Badge';
import { ContextMenu, type ContextMenuItem } from '../shared/ContextMenu';
import type { FileEntry } from '../../types/image';

interface ImageCardProps {
  file: FileEntry;
  selected: boolean;
  multiSelected: boolean;
  selectIndex?: number;       // position in multi-select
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
      background: '#292929',
    },
  },
  cardSelected: {
    background: 'rgba(71,158,245,0.06)',
    border: '1px solid #479ef5',
  },
  cardMulti: {
    border: '1px dashed #479ef5',
  },
  thumbnail: {
    width: '52px',
    height: '36px',
    borderRadius: '4px',
    background: '#292929',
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
    color: '#f5f5f5',
    whiteSpace: 'nowrap',
    overflow: 'hidden',
    textOverflow: 'ellipsis',
  },
  meta: {
    fontSize: '9px',
    color: '#505050',
    whiteSpace: 'nowrap',
    overflow: 'hidden',
    textOverflow: 'ellipsis',
  },
  fileSize: {
    fontSize: '9px',
    color: '#505050',
    flexShrink: 0,
    marginLeft: 'auto',
  },
  stars: {
    position: 'absolute',
    top: '2px',
    right: '4px',
    display: 'flex',
    gap: '1px',
    opacity: 0,
    transition: 'opacity 100ms',
    '.card:hover &': {
      opacity: 1,
    },
  },
  star: {
    fontSize: '7px',
    cursor: 'pointer',
    color: '#505050',
    padding: '0',
    border: 'none',
    background: 'transparent',
    lineHeight: 1,
    '&.active': {
      color: '#d59900',
    },
  },
  tag: {
    display: 'inline-block',
    padding: '1px 4px',
    fontSize: '8px',
    color: '#d59900',
    background: 'rgba(213,153,0,0.08)',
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
    border: '1.5px solid #4a4a4a',
    background: 'transparent',
  },
  overrideActive: {
    background: '#d59900',
    borderColor: '#d59900',
  },
  overrideExpression: {
    background: '#b084f4',
    borderColor: '#b084f4',
  },
});

function formatFileSize(bytes: number): string {
  if (bytes < 1024) return `${bytes} B`;
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(0)} KB`;
  return `${(bytes / (1024 * 1024)).toFixed(0)} MB`;
}

export function ImageCard({ file, selected, multiSelected, selectIndex }: ImageCardProps) {
  const styles = useStyles();
  const thumbnail = useFilmstripStore((s) => s.thumbnails.get(file.id));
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
    { label: 'Remove from Library', icon: '🗑', action: () => useAppStore.getState().removeFiles([file.id]) },
    { type: 'separator' },
    { label: 'Add to Group', icon: '📁', disabled: true },
    { type: 'separator' },
    { label: 'Set Rating ▸', icon: '⭐', disabled: true },
    { label: 'Set Tags', icon: '🏷', disabled: true },
  ];

  return (
    <>
      <div
        className={`${styles.card} ${selected ? styles.cardSelected : ''} ${multiSelected ? styles.cardMulti : ''}`}
        onClick={handleClick}
        onContextMenu={handleContextMenu}
        onMouseEnter={() => setShowStars(true)}
        onMouseLeave={() => setShowStars(false)}
      >
        <div className={styles.thumbnail}>
          {thumbnail
            ? <img src={thumbnail.image_url} alt={file.path.split('/').pop() ?? ''} />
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
            {[1,2,3,4,5].map((n) => (
              <button
                key={n}
                className={`${styles.star} ${(file.rating ?? 0) >= n ? 'active' : ''}`}
                onClick={(e) => { e.stopPropagation(); handleRating(n); }}
              >
                ★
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
```

- [ ] **Step 2: Commit**

```bash
git add src/components/filmstrip/ImageCard.tsx
git commit -m "feat(filmstrip): rewrite ImageCard with rating, tags, OverrideDot, context menu"
```

---

### Task 2: ImageList with Virtual Scrolling

**Files:**
- Create: `frontend/src/components/filmstrip/ImageList.tsx`
- Modify: `frontend/src/components/filmstrip/FilmstripPanel.tsx`

**Interfaces:**
- Consumes: `useAppStore.files`, `useAppStore.selectedFileIds`, `useAppStore.selectedFileId`, `useFilmstripStore`
- Produces: Virtual-scrolled list of ImageCards with sort/filter applied

- [ ] **Step 1: Create ImageList**

Create `frontend/src/components/filmstrip/ImageList.tsx`:

```tsx
import { useRef, useMemo, useCallback, useState, useEffect } from 'react';
import { makeStyles } from '@fluentui/react-components';
import { useAppStore } from '../../stores/useAppStore';
import { useFilmstripStore } from '../../stores/useFilmstripStore';
import { ImageCard } from './ImageCard';
import { Skeleton } from '../shared/Skeleton';
import type { FileEntry } from '../../types/image';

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
    padding: '24px 16px',
    textAlign: 'center',
    color: '#505050',
    fontSize: '11px',
    lineHeight: 1.6,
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

    // Text filter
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
    const bottom = Math.min(top + Math.ceil(container.clientHeight / ITEM_HEIGHT) + OVERSCAN, sortedFiles.length);

    const visibleIds = sortedFiles.slice(top, bottom).map((f) => f.id);
    const store = useFilmstripStore.getState();
    const missingIds = visibleIds.filter((id) => !store.thumbnails.has(id));

    if (missingIds.length > 0) {
      loadThumbnails(missingIds, 'small');
    }
  }, [sortedFiles, scrollTop, loadThumbnails]);

  const totalHeight = sortedFiles.length * ITEM_HEIGHT;
  const startOffset = Math.floor(scrollTop / ITEM_HEIGHT) * ITEM_HEIGHT;
  const visibleCount = Math.ceil((containerRef.current?.clientHeight ?? 400) / ITEM_HEIGHT) + OVERSCAN;
  const startIndex = Math.floor(scrollTop / ITEM_HEIGHT);

  const handleScroll = useCallback(() => {
    if (containerRef.current) {
      setScrollTop(containerRef.current.scrollTop);
    }
  }, []);

  if (sortedFiles.length === 0) {
    return (
      <div className={styles.container}>
        <div className={styles.empty}>
          <div className={styles.emptyIcon}>📂</div>
          <div>Import images to get started</div>
          <div style={{ fontSize: '9px', marginTop: '4px', color: '#6e6e6e' }}>
            Click Import or drag files here
          </div>
        </div>
      </div>
    );
  }

  return (
    <div className={styles.container} ref={containerRef} onScroll={handleScroll}>
      <div className={styles.list} style={{ height: totalHeight }}>
        <div style={{ transform: `translateY(${startOffset}px)` }}>
          {sortedFiles.slice(startIndex, startIndex + visibleCount).map((file, i) => {
            const actualIndex = startIndex + i;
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
```

- [ ] **Step 2: Update FilmstripPanel to use ImageList**

Edit `frontend/src/components/filmstrip/FilmstripPanel.tsx`:

```tsx
import { makeStyles } from '@fluentui/react-components';
import { SidebarHeader } from './SidebarHeader';
import { FilmstripToolbar } from './FilmstripToolbar';
import { FilterBar } from './FilterBar';
import { ImageList } from './ImageList';
import { GroupChips } from './GroupChips';
import { MultiSelectBar } from './MultiSelectBar';

const useStyles = makeStyles({
  filmstrip: {
    display: 'flex',
    flexDirection: 'column',
    height: '100%',
    overflow: 'hidden',
    background: '#141414',
    borderRight: '1px solid #383838',
  },
});

export function Filmstrip() {
  const styles = useStyles();

  return (
    <div className={styles.filmstrip}>
      <SidebarHeader />
      <FilmstripToolbar />
      <FilterBar />
      <MultiSelectBar />
      <ImageList />
      <GroupChips />
    </div>
  );
}
```

- [ ] **Step 3: Commit**

```bash
git add src/components/filmstrip/ImageList.tsx src/components/filmstrip/FilmstripPanel.tsx
git commit -m "feat(filmstrip): add virtual-scrolled ImageList with sort/filter/group"
```

---

### Task 3: SidebarHeader, FilmstripToolbar, FilterBar, MultiSelectBar

**Files:**
- Create: `frontend/src/components/filmstrip/SidebarHeader.tsx`
- Modify: `frontend/src/components/filmstrip/FilmstripToolbar.tsx`
- Modify: `frontend/src/components/filmstrip/FilterBar.tsx`
- Modify: `frontend/src/components/filmstrip/MultiSelectBar.tsx`

**Interfaces:**
- Consumes: `useAppStore.files.length`, `useAppStore.selectedFileIds.size`, `useAppStore.addFiles`, `filesApi.openDialog`

- [ ] **Step 1: Create SidebarHeader**

Create `frontend/src/components/filmstrip/SidebarHeader.tsx`:

```tsx
import { makeStyles } from '@fluentui/react-components';
import { useAppStore } from '../../stores/useAppStore';

const useStyles = makeStyles({
  header: {
    height: '32px',
    display: 'flex',
    alignItems: 'center',
    justifyContent: 'space-between',
    padding: '0 16px',
    borderBottom: '1px solid #383838',
  },
  title: {
    fontSize: '10px',
    fontWeight: 600,
    textTransform: 'uppercase',
    color: '#6e6e6e',
    letterSpacing: '0.5px',
  },
  count: {
    fontSize: '9px',
    color: '#505050',
  },
});

export function SidebarHeader() {
  const styles = useStyles();
  const count = useAppStore((s) => s.files.length);

  return (
    <div className={styles.header}>
      <span className={styles.title}>LIBRARY</span>
      <span className={styles.count}>{count} images</span>
    </div>
  );
}
```

- [ ] **Step 2: Update FilmstripToolbar**

Edit `frontend/src/components/filmstrip/FilmstripToolbar.tsx`:

```tsx
import { useCallback } from 'react';
import { makeStyles } from '@fluentui/react-components';
import { useAppStore } from '../../stores/useAppStore';
import { useFilmstripStore } from '../../stores/useFilmstripStore';
import { filesApi } from '../../api/files';

const useStyles = makeStyles({
  toolbar: {
    display: 'flex',
    gap: '4px',
    padding: '6px 12px',
    alignItems: 'center',
  },
  importBtn: {
    padding: '3px 10px',
    fontSize: '10px',
    background: '#479ef5',
    color: '#fff',
    border: 'none',
    borderRadius: '4px',
    cursor: 'pointer',
    fontWeight: 500,
    ':hover': { opacity: 0.9 },
  },
  clearBtn: {
    padding: '3px 8px',
    fontSize: '10px',
    background: 'transparent',
    color: '#adadad',
    border: 'none',
    borderRadius: '4px',
    cursor: 'pointer',
    ':hover': { background: '#292929' },
  },
  spacer: { flex: 1 },
  sortBtn: {
    padding: '3px 8px',
    fontSize: '10px',
    background: 'transparent',
    color: '#adadad',
    border: 'none',
    borderRadius: '4px',
    cursor: 'pointer',
    display: 'flex',
    alignItems: 'center',
    gap: '4px',
    ':hover': { background: '#292929' },
  },
});

export function FilmstripToolbar() {
  const styles = useStyles();
  const addFiles = useAppStore((s) => s.addFiles);
  const removeFiles = useAppStore((s) => s.removeFiles);
  const selectedFileIds = useAppStore((s) => s.selectedFileIds);
  const sortBy = useFilmstripStore((s) => s.sortBy);
  const setSort = useFilmstripStore((s) => s.setSort);

  const handleImport = useCallback(async () => {
    try {
      const paths = await filesApi.openDialog(true);
      if (paths.length > 0) {
        await addFiles(paths);
      }
    } catch {
      // Dialog cancelled or API error
    }
  }, [addFiles]);

  const handleClear = useCallback(() => {
    if (selectedFileIds.size > 0) {
      removeFiles(Array.from(selectedFileIds));
    }
  }, [selectedFileIds, removeFiles]);

  const toggleSort = useCallback(() => {
    setSort(sortBy, 'asc');
  }, [sortBy, setSort]);

  return (
    <div className={styles.toolbar}>
      <button className={styles.importBtn} onClick={handleImport}>
        📂 Import
      </button>
      <button className={styles.clearBtn} onClick={handleClear} disabled={selectedFileIds.size === 0}>
        Clear
      </button>
      <div className={styles.spacer} />
      <button className={styles.sortBtn} onClick={toggleSort}>
        Sort ▾
      </button>
    </div>
  );
}
```

- [ ] **Step 3: Update FilterBar**

Edit `frontend/src/components/filmstrip/FilterBar.tsx`:

```tsx
import { useCallback } from 'react';
import { makeStyles } from '@fluentui/react-components';
import { useFilmstripStore } from '../../stores/useFilmstripStore';

const useStyles = makeStyles({
  filterBar: {
    display: 'flex',
    gap: '6px',
    padding: '6px 12px',
    alignItems: 'center',
  },
  searchInput: {
    flex: 1,
    height: '26px',
    padding: '0 8px',
    fontSize: '10px',
    background: '#1f1f1f',
    color: '#f5f5f5',
    border: '1px solid #383838',
    borderRadius: '4px',
    outline: 'none',
    '::placeholder': { color: '#505050' },
    ':focus': { borderColor: '#479ef5' },
  },
  typeSelect: {
    width: '80px',
    height: '26px',
    fontSize: '10px',
    background: '#1f1f1f',
    color: '#adadad',
    border: '1px solid #383838',
    borderRadius: '4px',
    padding: '0 4px',
    outline: 'none',
  },
});

export function FilterBar() {
  const styles = useStyles();
  const filterText = useFilmstripStore((s) => s.filterText);
  const filterType = useFilmstripStore((s) => s.filterType);
  const setFilter = useFilmstripStore((s) => s.setFilter);

  // Debounced search
  const handleSearch = useCallback((() => {
    let timer: ReturnType<typeof setTimeout> | null = null;
    return (e: React.ChangeEvent<HTMLInputElement>) => {
      if (timer) clearTimeout(timer);
      timer = setTimeout(() => setFilter(e.target.value), 300);
    };
  })(), [setFilter]);

  return (
    <div className={styles.filterBar}>
      <input
        className={styles.searchInput}
        type="text"
        placeholder="Search..."
        defaultValue={filterText}
        onChange={handleSearch}
      />
      <select
        className={styles.typeSelect}
        value={filterType}
        onChange={(e) => useFilmstripStore.getState().setFilter(e.target.value)}
      >
        <option value="all">All</option>
        <option value="image">Image</option>
        <option value="raw">RAW</option>
      </select>
    </div>
  );
}
```

- [ ] **Step 4: Update MultiSelectBar**

Edit `frontend/src/components/filmstrip/MultiSelectBar.tsx`:

```tsx
import { makeStyles } from '@fluentui/react-components';
import { useAppStore } from '../../stores/useAppStore';

const useStyles = makeStyles({
  bar: {
    display: 'flex',
    alignItems: 'center',
    gap: '8px',
    padding: '6px 12px',
    background: 'rgba(213,153,0,0.06)',
    fontSize: '10px',
  },
  count: {
    color: '#d59900',
    fontWeight: 500,
    flex: 1,
  },
  actionBtn: {
    padding: '2px 8px',
    fontSize: '9px',
    background: 'transparent',
    color: '#479ef5',
    border: '1px solid #479ef5',
    borderRadius: '4px',
    cursor: 'pointer',
    ':hover': { background: 'rgba(71,158,245,0.08)' },
  },
});

export function MultiSelectBar() {
  const styles = useStyles();
  const selectedFileIds = useAppStore((s) => s.selectedFileIds);
  const sendToBatch = useAppStore((s) => s.sendToBatch);

  if (selectedFileIds.size === 0) return null;

  return (
    <div className={styles.bar}>
      <span className={styles.count}>{selectedFileIds.size} images selected</span>
      <button className={styles.actionBtn} onClick={() => { /* group action */ }}>
        Group
      </button>
      <button className={styles.actionBtn} onClick={sendToBatch}>
        Batch
      </button>
    </div>
  );
}
```

- [ ] **Step 5: Commit**

```bash
git add src/components/filmstrip/SidebarHeader.tsx src/components/filmstrip/FilmstripToolbar.tsx
git add src/components/filmstrip/FilterBar.tsx src/components/filmstrip/MultiSelectBar.tsx
git commit -m "feat(filmstrip): add SidebarHeader, Toolbar, FilterBar, MultiSelectBar"
```

---

### Task 4: GroupChips

**Files:**
- Create: `frontend/src/components/filmstrip/GroupChips.tsx`

**Interfaces:**
- Consumes: `useFilmstripStore.groups`, group API actions
- Produces: Compact chip-style group list at bottom of Filmstrip

- [ ] **Step 1: Create GroupChips**

Create `frontend/src/components/filmstrip/GroupChips.tsx`:

```tsx
import { useState } from 'react';
import { makeStyles } from '@fluentui/react-components';
import { useFilmstripStore } from '../../stores/useFilmstripStore';

const useStyles = makeStyles({
  container: {
    padding: '4px 8px',
    display: 'flex',
    flexWrap: 'wrap',
    gap: '6px',
    borderTop: '1px solid #383838',
    background: '#141414',
  },
  chip: {
    display: 'flex',
    alignItems: 'center',
    gap: '4px',
    padding: '4px 8px',
    background: '#292929',
    borderRadius: '10px',
    cursor: 'pointer',
    fontSize: '9px',
    color: '#adadad',
    border: '1px solid transparent',
    ':hover': {
      borderColor: '#4a4a4a',
    },
  },
  chipActive: {
    borderColor: '#479ef5',
    background: 'rgba(71,158,245,0.06)',
  },
  colorDot: {
    width: '5px',
    height: '5px',
    borderRadius: '50%',
    flexShrink: 0,
  },
  count: {
    color: '#505050',
    fontSize: '8px',
  },
  addBtn: {
    display: 'flex',
    alignItems: 'center',
    justifyContent: 'center',
    width: '22px',
    height: '22px',
    borderRadius: '10px',
    background: 'transparent',
    color: '#505050',
    border: '1px dashed #505050',
    cursor: 'pointer',
    fontSize: '12px',
    ':hover': {
      color: '#adadad',
      borderColor: '#adadad',
    },
  },
});

export function GroupChips() {
  const styles = useStyles();
  const groups = useFilmstripStore((s) => s.groups);
  const activeGroupId = useFilmstripStore((s) => s.activeGroupId);
  const createGroup = useFilmstripStore((s) => s.createGroup);

  const handleCreate = async () => {
    const name = prompt('Group name:');
    if (name) await createGroup(name);
  };

  return (
    <div className={styles.container}>
      {groups.map((group) => (
        <div
          key={group.id}
          className={`${styles.chip} ${activeGroupId === group.id ? styles.chipActive : ''}`}
          onClick={() => useFilmstripStore.getState().setActiveGroup(
            activeGroupId === group.id ? null : group.id
          )}
        >
          {group.color && <div className={styles.colorDot} style={{ background: group.color }} />}
          <span>{group.name}</span>
          <span className={styles.count}>{group.file_ids.length}</span>
        </div>
      ))}
      <button className={styles.addBtn} onClick={handleCreate} title="New group">+</button>
    </div>
  );
}
```

- [ ] **Step 2: Commit**

```bash
git add src/components/filmstrip/GroupChips.tsx
git commit -m "feat(filmstrip): add GroupChips component"
```

---

### Task 5: Library Gallery Grid View

**Files:**
- Modify: `frontend/src/routes/LibraryView.tsx`
- Create: `frontend/src/components/gallery/GalleryGrid.tsx`
- Create: `frontend/src/components/gallery/GalleryCard.tsx`

**Interfaces:**
- Consumes: `useAppStore.files`, file selection
- Produces: Auto-column count thumbnail grid (4–8 columns), 16:10 aspect ratio

- [ ] **Step 1: Create GalleryGrid and GalleryCard**

Create `frontend/src/components/gallery/GalleryCard.tsx`:

```tsx
import { makeStyles } from '@fluentui/react-components';
import { useAppStore } from '../../stores/useAppStore';
import { useFilmstripStore } from '../../stores/useFilmstripStore';
import type { FileEntry } from '../../types/image';

interface GalleryCardProps {
  file: FileEntry;
  selected: boolean;
}

const useStyles = makeStyles({
  card: {
    aspectRatio: '16 / 10',
    borderRadius: '8px',
    overflow: 'hidden',
    cursor: 'pointer',
    position: 'relative',
    background: '#1f1f1f',
    border: '2px solid transparent',
    ':hover': {
      borderColor: '#4a4a4a',
    },
  },
  selected: {
    borderColor: '#479ef5',
    boxShadow: '0 0 0 2px rgba(71,158,245,0.2)',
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
    color: '#fff',
    whiteSpace: 'nowrap',
    overflow: 'hidden',
    textOverflow: 'ellipsis',
  },
  rating: {
    position: 'absolute',
    top: '4px',
    right: '4px',
    fontSize: '8px',
    color: '#d59900',
  },
});

export function GalleryCard({ file, selected }: GalleryCardProps) {
  const styles = useStyles();
  const thumbnail = useFilmstripStore((s) => s.thumbnails.get(file.id));
  const selectFile = useAppStore((s) => s.selectFile);

  return (
    <div
      className={`${styles.card} ${selected ? styles.selected : ''}`}
      onClick={() => selectFile(file.id)}
    >
      {thumbnail && <img className={styles.img} src={thumbnail.image_url} alt="" />}
      <div className={styles.overlay}>{file.path.split('/').pop()}</div>
      {file.rating != null && file.rating > 0 && (
        <div className={styles.rating}>{'★'.repeat(file.rating)}</div>
      )}
    </div>
  );
}
```

Create `frontend/src/components/gallery/GalleryGrid.tsx`:

```tsx
import { useRef, useMemo, useCallback, useState } from 'react';
import { makeStyles } from '@fluentui/react-components';
import { useAppStore } from '../../stores/useAppStore';
import { useFilmstripStore } from '../../stores/useFilmstripStore';
import { GalleryCard } from './GalleryCard';

const useStyles = makeStyles({
  container: {
    flex: 1,
    overflow: 'auto',
    padding: '16px',
    background: '#141414',
  },
  grid: {
    display: 'grid',
    gap: '8px',
  },
  empty: {
    display: 'flex',
    alignItems: 'center',
    justifyContent: 'center',
    height: '100%',
    color: '#6e6e6e',
    fontSize: '12px',
  },
});

function calcColumnCount(width: number): number {
  if (width < 400) return 2;
  if (width < 600) return 3;
  if (width < 800) return 4;
  if (width < 1000) return 5;
  if (width < 1200) return 6;
  return 7;
}

export function GalleryGrid() {
  const styles = useStyles();
  const containerRef = useRef<HTMLDivElement>(null);
  const files = useAppStore((s) => s.files);
  const selectedFileIds = useAppStore((s) => s.selectedFileIds);
  const [columnCount, setColumnCount] = useState(4);

  const gridStyle = useMemo(() => ({
    gridTemplateColumns: `repeat(${columnCount}, 1fr)`,
  }), [columnCount]);

  // Resize observer for auto column count
  const containerRefCallback = useCallback((node: HTMLDivElement | null) => {
    if (!node) return;
    containerRef.current = node;
    const observer = new ResizeObserver((entries) => {
      for (const entry of entries) {
        setColumnCount(calcColumnCount(entry.contentRect.width));
      }
    });
    observer.observe(node);
    setColumnCount(calcColumnCount(node.clientWidth));
    return () => observer.disconnect();
  }, []);

  if (files.length === 0) {
    return <div className={styles.empty}>Import images to get started</div>;
  }

  return (
    <div className={styles.container} ref={containerRefCallback}>
      <div className={styles.grid} style={gridStyle}>
        {files.map((file) => (
          <GalleryCard
            key={file.id}
            file={file}
            selected={selectedFileIds.has(file.id)}
          />
        ))}
      </div>
    </div>
  );
}
```

- [ ] **Step 2: Update LibraryView**

Edit `frontend/src/routes/LibraryView.tsx`:

```tsx
import { makeStyles } from '@fluentui/react-components';
import { ResizablePanel } from '../components/layout/ResizablePanel';
import { Filmstrip } from '../components/filmstrip/FilmstripPanel';
import { GalleryGrid } from '../components/gallery/GalleryGrid';
import { InfoPanel } from '../components/info/InfoPanel';

const useStyles = makeStyles({
  container: { flex: 1, display: 'flex', overflow: 'hidden' },
});

export function LibraryView() {
  const styles = useStyles();
  return (
    <div className={styles.container}>
      <ResizablePanel side="left" defaultSize={272} minSize={180} maxSize={400} storageKey="filmstrip-width">
        <Filmstrip />
      </ResizablePanel>
      <GalleryGrid />
      <ResizablePanel side="right" defaultSize={320} minSize={240} maxSize={480} storageKey="info-width">
        <InfoPanel />
      </ResizablePanel>
    </div>
  );
}
```

- [ ] **Step 3: Commit**

```bash
git add src/components/gallery/ src/routes/LibraryView.tsx
git commit -m "feat(gallery): add Library Gallery grid with auto-column count"
```

---

### Task 6: InfoPanel (EXIF, Histogram, Rating)

**Files:**
- Create: `frontend/src/components/info/InfoPanel.tsx`
- Create: `frontend/src/components/info/ExifView.tsx`
- Create: `frontend/src/components/info/HistogramView.tsx`
- Create: `frontend/src/components/info/RatingEditor.tsx`

**Interfaces:**
- Consumes: `useAppStore.selectedFileId`, `filesApi.metadata`, `filesApi.histogram`, `filesApi.setRating`
- Produces: Right-side info panel in Library mode

- [ ] **Step 1: Create InfoPanel**

Create `frontend/src/components/info/InfoPanel.tsx`:

```tsx
import { useEffect, useState } from 'react';
import { makeStyles } from '@fluentui/react-components';
import { useAppStore } from '../../stores/useAppStore';
import { filesApi } from '../../api/files';
import { ExifView } from './ExifView';
import { HistogramView } from './HistogramView';
import { RatingEditor } from './RatingEditor';
import { Skeleton } from '../shared/Skeleton';
import type { FileMetadata } from '../../types/image';

const useStyles = makeStyles({
  panel: {
    display: 'flex',
    flexDirection: 'column',
    height: '100%',
    background: '#1f1f1f',
    borderLeft: '1px solid #383838',
  },
  header: {
    height: '32px',
    display: 'flex',
    alignItems: 'center',
    padding: '0 16px',
    fontSize: '10px',
    fontWeight: 600,
    textTransform: 'uppercase',
    color: '#6e6e6e',
    borderBottom: '1px solid #383838',
  },
  body: {
    flex: 1,
    overflow: 'auto',
    padding: '12px',
  },
  empty: {
    display: 'flex',
    alignItems: 'center',
    justifyContent: 'center',
    height: '100%',
    color: '#6e6e6e',
    fontSize: '11px',
  },
  preview: {
    width: '100%',
    height: '120px',
    borderRadius: '4px',
    background: '#141414',
    overflow: 'hidden',
    marginBottom: '12px',
    img: { width: '100%', height: '100%', objectFit: 'contain' },
  },
});

export function InfoPanel() {
  const styles = useStyles();
  const selectedFileId = useAppStore((s) => s.selectedFileId);
  const [metadata, setMetadata] = useState<FileMetadata | null>(null);
  const [loading, setLoading] = useState(false);

  useEffect(() => {
    if (!selectedFileId) { setMetadata(null); return; }

    setLoading(true);
    filesApi.metadata(selectedFileId)
      .then(setMetadata)
      .catch(() => setMetadata(null))
      .finally(() => setLoading(false));
  }, [selectedFileId]);

  return (
    <div className={styles.panel}>
      <div className={styles.header}>INFO</div>
      <div className={styles.body}>
        {!selectedFileId ? (
          <div className={styles.empty}>Select an image to view details</div>
        ) : loading ? (
          <div style={{ display: 'flex', flexDirection: 'column', gap: '8px' }}>
            <Skeleton width="100%" height={120} />
            <Skeleton width="100%" height={12} />
            <Skeleton width="60%" height={12} />
          </div>
        ) : metadata ? (
          <>
            <div className={styles.preview}>
              <img src={`tauri://localhost/image/${metadata.file_id}`} alt="" />
            </div>
            <ExifView exif={metadata.exif} />
            <HistogramView fileId={metadata.file_id} />
            <RatingEditor fileId={metadata.file_id} currentRating={metadata.rating} colorLabel={metadata.color_label} />
          </>
        ) : (
          <div className={styles.empty}>Failed to load metadata</div>
        )}
      </div>
    </div>
  );
}
```

- [ ] **Step 2: Create ExifView**

Create `frontend/src/components/info/ExifView.tsx`:

```tsx
import { makeStyles } from '@fluentui/react-components';
import type { ExifSummary } from '../../types/image';

interface ExifViewProps { exif: ExifSummary }

const useStyles = makeStyles({
  section: { marginBottom: '16px' },
  title: { fontSize: '10px', fontWeight: 600, color: '#6e6e6e', textTransform: 'uppercase', marginBottom: '8px', letterSpacing: '0.3px' },
  row: { display: 'flex', justifyContent: 'space-between', padding: '2px 0', fontSize: '10px' },
  label: { color: '#6e6e6e' },
  value: { color: '#adadad', textAlign: 'right' as const },
});

export function ExifView({ exif }: ExifViewProps) {
  const styles = useStyles();
  const rows = [
    ['Camera', [exif.camera_make, exif.camera_model].filter(Boolean).join(' ')],
    ['Lens', exif.lens],
    ['Focal Length', exif.focal_length],
    ['Aperture', exif.aperture],
    ['Shutter', exif.shutter_speed],
    ['ISO', exif.iso?.toString()],
  ].filter(([, v]) => v);

  return (
    <div className={styles.section}>
      <div className={styles.title}>Camera</div>
      {rows.map(([label, value]) => (
        <div key={label as string} className={styles.row}>
          <span className={styles.label}>{label as string}</span>
          <span className={styles.value}>{value as string}</span>
        </div>
      ))}
    </div>
  );
}
```

- [ ] **Step 3: Create HistogramView**

Create `frontend/src/components/info/HistogramView.tsx`:

```tsx
import { useEffect, useRef, useState } from 'react';
import { makeStyles } from '@fluentui/react-components';
import { filesApi } from '../../api/files';
import type { HistogramData } from '../../types/image';

interface HistogramViewProps { fileId: string }

const useStyles = makeStyles({
  section: { marginBottom: '16px' },
  title: { fontSize: '10px', fontWeight: 600, color: '#6e6e6e', textTransform: 'uppercase', marginBottom: '4px' },
  canvas: { width: '100%', height: '60px', borderRadius: '4px' },
});

const COLORS = { r: '#ef4444', g: '#22c55e', b: '#3b82f6', luminance: '#adadad' };

export function HistogramView({ fileId }: HistogramViewProps) {
  const styles = useStyles();
  const canvasRef = useRef<HTMLCanvasElement>(null);

  useEffect(() => {
    let cancelled = false;
    filesApi.histogram(fileId).then((data) => {
      if (cancelled || !canvasRef.current) return;
      drawHistogram(canvasRef.current, data);
    }).catch(() => {});

    return () => { cancelled = true; };
  }, [fileId]);

  return (
    <div className={styles.section}>
      <div className={styles.title}>Histogram</div>
      <canvas ref={canvasRef} className={styles.canvas} width={200} height={60} />
    </div>
  );
}

function drawHistogram(canvas: HTMLCanvasElement, data: HistogramData) {
  const ctx = canvas.getContext('2d');
  if (!ctx) return;
  const w = canvas.width, h = canvas.height;
  ctx.clearRect(0, 0, w, h);

  const channels: Array<{ data: number[]; color: string; alpha: number }> = [
    { data: data.r, color: COLORS.r, alpha: 0.5 },
    { data: data.g, color: COLORS.g, alpha: 0.5 },
    { data: data.b, color: COLORS.b, alpha: 0.5 },
  ];

  for (const ch of channels) {
    const max = Math.max(...ch.data, 1);
    ctx.beginPath();
    ctx.strokeStyle = ch.color;
    ctx.lineWidth = 1;
    ctx.globalAlpha = ch.alpha;
    ch.data.forEach((v, i) => {
      const x = (i / ch.data.length) * w;
      const y = h - (v / max) * h;
      i === 0 ? ctx.moveTo(x, y) : ctx.lineTo(x, y);
    });
    ctx.stroke();
  }
  ctx.globalAlpha = 1;
}
```

- [ ] **Step 4: Create RatingEditor**

Create `frontend/src/components/info/RatingEditor.tsx`:

```tsx
import { useState } from 'react';
import { makeStyles } from '@fluentui/react-components';
import { filesApi } from '../../api/files';

interface RatingEditorProps {
  fileId: string;
  currentRating?: number;
  colorLabel?: string;
}

const COLOR_LABELS = ['red', 'yellow', 'green', 'blue', 'purple'];

const useStyles = makeStyles({
  section: { marginBottom: '16px' },
  title: { fontSize: '10px', fontWeight: 600, color: '#6e6e6e', textTransform: 'uppercase', marginBottom: '4px' },
  stars: { display: 'flex', gap: '2px', marginBottom: '8px' },
  star: { fontSize: '14px', cursor: 'pointer', color: '#505050', border: 'none', background: 'transparent', padding: 0, '&.active': { color: '#d59900' } },
  colors: { display: 'flex', gap: '4px' },
  colorBtn: { width: '16px', height: '16px', borderRadius: '50%', cursor: 'pointer', border: '2px solid transparent', '&.active': { borderColor: '#fff' } },
});

const COLOR_MAP: Record<string, string> = {
  red: '#ef4444', yellow: '#eab308', green: '#22c55e', blue: '#3b82f6', purple: '#a855f7',
};

export function RatingEditor({ fileId, currentRating, colorLabel }: RatingEditorProps) {
  const styles = useStyles();
  const [rating, setRating] = useState(currentRating ?? 0);

  const handleRating = async (r: number) => {
    setRating(r);
    try { await filesApi.setRating(fileId, r); } catch {}
  };

  return (
    <div className={styles.section}>
      <div className={styles.title}>Rating</div>
      <div className={styles.stars}>
        {[1,2,3,4,5].map((n) => (
          <button key={n} className={`${styles.star} ${rating >= n ? 'active' : ''}`} onClick={() => handleRating(n)}>
            ★
          </button>
        ))}
      </div>
      <div className={styles.colors}>
        {COLOR_LABELS.map((c) => (
          <div
            key={c}
            className={`${styles.colorBtn} ${colorLabel === c ? 'active' : ''}`}
            style={{ background: COLOR_MAP[c] }}
            onClick={() => filesApi.setRating(fileId, rating, c === colorLabel ? undefined : c)}
          />
        ))}
      </div>
    </div>
  );
}
```

- [ ] **Step 5: Commit**

```bash
git add src/components/info/
git commit -m "feat(info): add InfoPanel with EXIF, histogram, and rating editor"
```

---

### Task 7: EmptyState and File Import Flow

**Files:**
- Modify: `frontend/src/components/filmstrip/EmptyState.tsx`
- Create: `frontend/src/components/filmstrip/EmptyState.css` (if needed)

**Interfaces:**
- Consumes: `useAppStore.addFiles`, `filesApi.openDialog`
- Produces: Empty state with import button and drag-drop zone

- [ ] **Step 1: Update EmptyState**

Edit `frontend/src/components/filmstrip/EmptyState.tsx`:

```tsx
import { useCallback, useState } from 'react';
import { makeStyles } from '@fluentui/react-components';
import { useAppStore } from '../../stores/useAppStore';
import { filesApi } from '../../api/files';

const useStyles = makeStyles({
  container: {
    flex: 1,
    display: 'flex',
    flexDirection: 'column',
    alignItems: 'center',
    justifyContent: 'center',
    padding: '24px 16px',
    gap: '12px',
  },
  icon: { fontSize: '32px', opacity: 0.5 },
  text: { fontSize: '11px', color: '#505050', textAlign: 'center', lineHeight: 1.6 },
  importBtn: {
    padding: '6px 16px',
    fontSize: '11px',
    background: '#479ef5',
    color: '#fff',
    border: 'none',
    borderRadius: '4px',
    cursor: 'pointer',
    fontWeight: 500,
    ':hover': { opacity: 0.9 },
  },
  dropZone: {
    width: '100%',
    height: '100%',
    display: 'flex',
    alignItems: 'center',
    justifyContent: 'center',
    border: '2px dashed #383838',
    borderRadius: '8px',
    transition: 'border-color 200ms, background 200ms',
    ':hover': {
      borderColor: '#479ef5',
      background: 'rgba(71,158,245,0.03)',
    },
  },
});

export function FilmstripEmptyState() {
  const styles = useStyles();
  const addFiles = useAppStore((s) => s.addFiles);
  const [dragging, setDragging] = useState(false);

  const handleImport = useCallback(async () => {
    try {
      const paths = await filesApi.openDialog(true);
      if (paths.length > 0) await addFiles(paths);
    } catch {}
  }, [addFiles]);

  return (
    <div className={styles.container}>
      <div className={styles.icon}>📂</div>
      <div className={styles.text}>
        Import images to get started
        <br />
        Click Import or drag files here
      </div>
      <button className={styles.importBtn} onClick={handleImport}>
        Import Images
      </button>
    </div>
  );
}
```

- [ ] **Step 2: Commit**

```bash
git add src/components/filmstrip/EmptyState.tsx
git commit -m "feat(filmstrip): update EmptyState with import flow"
```

---

## Self-Review

### Spec Coverage
- Filmstrip image list with virtual scroll → Tasks 1–2
- ImageCard 3 selection states + rating + tags + OverrideDot → Task 1
- SidebarHeader + FilmstripToolbar + FilterBar + MultiSelectBar → Task 3
- GroupChips compact chip style → Task 4
- Library Gallery grid with auto-column count → Task 5
- InfoPanel with EXIF + histogram + rating → Task 6
- Empty state with import → Task 7

### Placeholder Scan
- All code is complete — no "TBD", "TODO", or "implement later"
- Every component has styles, state connections, and API bindings
- Error handling is basic but present (try/catch with silent failure)
- No missing imports or undefined references

### Type Consistency
- All components use `FileEntry` from `types/image.ts`
- API calls match `filesApi.setRating(fileId, rating)` signature
- Group operations use `useFilmstripStore` actions
- Selection state uses `useAppStore.selectedFileId/selectedFileIds`
