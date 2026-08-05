import { useEffect, useRef } from 'react';
import { makeStyles } from '@fluentui/react-components';

export interface ContextMenuItem {
  label?: string;
  icon?: string;
  shortcut?: string;
  danger?: boolean;
  disabled?: boolean;
  type?: 'item' | 'separator';
  action?: () => void;
}

export interface ContextMenuProps {
  items: ContextMenuItem[];
  position: { x: number; y: number };
  onClose: () => void;
}

const useStyles = makeStyles({
  overlay: {
    position: 'fixed',
    inset: 0,
    zIndex: 10000,
  },
  menu: {
    position: 'fixed',
    zIndex: 10001,
    background: 'var(--neutralBg3)',
    border: '1px solid var(--neutralStroke1)',
    borderRadius: '6px',
    minWidth: '160px',
    padding: '4px',
    boxShadow: 'var(--shadow16)',
  },
  item: {
    display: 'flex',
    alignItems: 'center',
    gap: '8px',
    padding: '6px 12px',
    borderRadius: '4px',
    cursor: 'pointer',
    fontSize: '12px',
    color: 'var(--neutralFg1)',
    ':hover': {
      background: 'var(--neutralBg4)',
    },
  },
  itemDanger: {
    color: 'var(--dangerFg)',
  },
  itemDisabled: {
    color: 'var(--neutralFg4)',
    cursor: 'default',
    ':hover': {
      background: 'transparent',
    },
  },
  separator: {
    height: '1px',
    background: 'var(--neutralStroke1)',
    margin: '4px 8px',
  },
  shortcut: {
    marginLeft: 'auto',
    color: 'var(--neutralFg3)',
    fontSize: '10px',
  },
  icon: {
    width: '16px',
    textAlign: 'center',
    fontSize: '12px',
  },
});

export function ContextMenu({ items, position, onClose }: ContextMenuProps) {
  const styles = useStyles();
  const menuRef = useRef<HTMLDivElement>(null);

  useEffect(() => {
    const handleClick = (e: MouseEvent) => {
      if (menuRef.current && !menuRef.current.contains(e.target as Node)) {
        onClose();
      }
    };
    const handleEscape = (e: KeyboardEvent) => {
      if (e.key === 'Escape') onClose();
    };
    // Delay to avoid immediate close from the same right-click。
    // F01：保存 timeout id，cleanup 中 clearTimeout + 同步移除已注册的监听——
    // 旧实现 setTimeout(0) 内注册的监听在 StrictMode/快速开关下泄漏（成对悬挂）
    let timeoutId: ReturnType<typeof setTimeout> | null = null;
    timeoutId = setTimeout(() => {
      window.addEventListener('mousedown', handleClick);
      window.addEventListener('keydown', handleEscape);
    }, 0);
    return () => {
      if (timeoutId) clearTimeout(timeoutId);
      window.removeEventListener('mousedown', handleClick);
      window.removeEventListener('keydown', handleEscape);
    };
  }, [onClose]);

  // Adjust position to keep menu within viewport
  const adjustedX = Math.min(position.x, window.innerWidth - 200);
  const adjustedY = Math.min(position.y, window.innerHeight - items.length * 32);

  return (
    <>
      <div className={styles.overlay} />
      <div
        ref={menuRef}
        role="menu"
        aria-orientation="vertical"
        className={styles.menu}
        style={{ left: adjustedX, top: adjustedY }}
        data-testid="context-menu"
      >
        {items.map((item, i) => {
          if (item.type === 'separator') {
            return <div key={i} className={styles.separator} />;
          }
          return (
            <div
              key={i}
              role="menuitem"
              aria-disabled={item.disabled ? true : undefined}
              className={`${styles.item} ${item.danger ? styles.itemDanger : ''} ${item.disabled ? styles.itemDisabled : ''}`}
              onClick={() => {
                if (!item.disabled && item.action) {
                  item.action();
                  onClose();
                }
              }}
            >
              {item.icon && <span className={styles.icon}>{item.icon}</span>}
              <span>{item.label}</span>
              {item.shortcut && <span className={styles.shortcut}>{item.shortcut}</span>}
            </div>
          );
        })}
      </div>
    </>
  );
}
