import { useRef, useMemo, useState, useEffect } from 'react';
import { makeStyles } from '@fluentui/react-components';
import { useAppStore } from '../../stores/useAppStore';
import { GalleryCard } from './GalleryCard';

const useStyles = makeStyles({
  container: {
    flex: 1,
    overflow: 'auto',
    padding: 'var(--spacing-l)',
    background: 'var(--neutralBg1)',
  },
  grid: {
    display: 'grid',
    gap: 'var(--spacing-s)',
  },
  empty: {
    display: 'flex',
    alignItems: 'center',
    justifyContent: 'center',
    height: '100%',
    color: 'var(--neutralFg3)',
    fontSize: 'var(--fontSizeBody1)',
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

  // Resize observer for auto column count。
  // F01：空库时容器未挂载（early return 在 observer 建立之前），observer 永不
  // 建立、列数冻结为 4——依赖 files.length，首次非空后重新 attach
  useEffect(() => {
    if (files.length === 0) return;
    const node = containerRef.current;
    if (!node) return;
    const observer = new ResizeObserver((entries) => {
      for (const entry of entries) {
        setColumnCount(calcColumnCount(entry.contentRect.width));
      }
    });
    observer.observe(node);
    setColumnCount(calcColumnCount(node.clientWidth));
    return () => observer.disconnect();
  }, [files.length]);

  if (files.length === 0) {
    return <div className={styles.empty}>Import images to get started</div>;
  }

  return (
    <div className={styles.container} ref={containerRef} data-testid="gallery-grid">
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
