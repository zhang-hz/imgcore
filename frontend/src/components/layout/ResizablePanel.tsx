import { useState, useCallback, useEffect, useRef, type ReactNode } from 'react';
import { makeStyles, tokens } from '@fluentui/react-components';
import { Splitter } from './Splitter';

interface ResizablePanelProps {
  side: 'left' | 'right';
  defaultSize: number;
  minSize?: number;
  maxSize?: number;
  children: ReactNode;
  storageKey?: string; // localStorage key for persistence
  collapsed?: boolean; // controlled collapsed state
  onToggleCollapse?: (collapsed: boolean) => void; // collapse state change callback
}

const useStyles = makeStyles({
  container: {
    display: 'flex',
    overflow: 'hidden',
  },
  panel: {
    overflow: 'hidden',
    display: 'flex',
    flexDirection: 'column',
    background: tokens.colorNeutralBackground1,
  },
  panelAnimating: {
    transition: 'width 200ms ease',
  },
  collapsed: {
    width: '12px !important',
    minWidth: '12px',
    display: 'flex',
    alignItems: 'center',
    justifyContent: 'center',
    cursor: 'pointer',
    ':hover': {
      background: tokens.colorNeutralBackground2,
    },
  },
  collapseIcon: {
    writingMode: 'vertical-lr',
    fontSize: '10px',
    color: tokens.colorNeutralForeground3,
    userSelect: 'none',
  },
});

export function ResizablePanel({
  side,
  defaultSize,
  minSize = 180,
  maxSize = 600,
  children,
  storageKey,
  collapsed: controlledCollapsed,
  onToggleCollapse,
}: ResizablePanelProps) {
  const styles = useStyles();
  const isControlled = controlledCollapsed !== undefined;

  const getSavedSize = () => {
    if (!storageKey) return defaultSize;
    try {
      return parseInt(localStorage.getItem(storageKey) ?? String(defaultSize), 10);
    } catch {
      return defaultSize;
    }
  };

  const [internalCollapsed, setInternalCollapsed] = useState(false);
  const [size, setSize] = useState(getSavedSize);
  const [isAnimating, setIsAnimating] = useState(false);
  const panelRef = useRef<HTMLDivElement>(null);
  const dragCount = useRef(0);

  useEffect(() => {
    const el = panelRef.current;
    if (!el || !isAnimating) return;
    const onEnd = () => setIsAnimating(false);
    el.addEventListener('transitionend', onEnd);
    return () => el.removeEventListener('transitionend', onEnd);
  }, [isAnimating]);

  const collapsed = isControlled ? controlledCollapsed : internalCollapsed;

  // Save to localStorage on change
  useEffect(() => {
    if (storageKey && !collapsed) {
      localStorage.setItem(storageKey, String(size));
    }
  }, [size, collapsed, storageKey]);

  const handleResize = useCallback(
    (delta: number) => {
      dragCount.current++;
      setIsAnimating(false);
      setSize((prev) => {
        const next = side === 'left' ? prev + delta : prev - delta;
        return Math.max(minSize, Math.min(maxSize, next));
      });
    },
    [side, minSize, maxSize],
  );

  const handleCollapseToggle = useCallback(() => {
    const next = !collapsed;
    setIsAnimating(true);
    if (!isControlled) {
      setInternalCollapsed(next);
    }
    onToggleCollapse?.(next);
  }, [collapsed, isControlled, onToggleCollapse]);

  if (collapsed) {
    return (
      <div
        className={`${styles.panel} ${styles.collapsed}`}
        onClick={handleCollapseToggle}
        role="button"
        tabIndex={0}
        aria-label="展开面板"
        onKeyDown={(e) => {
          if (e.key === 'Enter' || e.key === ' ') {
            e.preventDefault();
            handleCollapseToggle();
          }
        }}
        data-testid="resizable-panel-collapsed"
      >
        <span className={styles.collapseIcon}>{'≡'}</span>
      </div>
    );
  }

  return (
    <div className={styles.container} data-testid="resizable-panel">
      {side === 'right' && <Splitter onResize={handleResize} />}
      <div ref={panelRef} className={`${styles.panel} ${isAnimating ? styles.panelAnimating : ''}`} style={{ width: size, minWidth: minSize }}>
        {children}
      </div>
      {side === 'left' && <Splitter onResize={handleResize} />}
    </div>
  );
}
