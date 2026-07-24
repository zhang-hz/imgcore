import { useCallback, useState, useEffect, useRef } from 'react';

export interface ContextMenuState {
  x: number;
  y: number;
  isOpen: boolean;
}

export interface UseContextMenuOptions {
  /** Class name to identify the context menu target */
  targetSelector?: string;
}

export function useContextMenu(options: UseContextMenuOptions = {}) {
  const [menuState, setMenuState] = useState<ContextMenuState>({ x: 0, y: 0, isOpen: false });
  const menuRef = useRef<HTMLDivElement>(null);

  const showMenu = useCallback((e: React.MouseEvent) => {
    e.preventDefault();
    e.stopPropagation();
    setMenuState({ x: e.clientX, y: e.clientY, isOpen: true });
  }, []);

  const hideMenu = useCallback(() => {
    setMenuState((s) => ({ ...s, isOpen: false }));
  }, []);

  useEffect(() => {
    if (!menuState.isOpen) return;

    const handleClick = (e: MouseEvent) => {
      if (menuRef.current && !menuRef.current.contains(e.target as Node)) {
        hideMenu();
      }
    };

    const handleContextMenu = (e: MouseEvent) => {
      if (options.targetSelector) {
        const target = (e.target as HTMLElement).closest(options.targetSelector);
        if (!target) {
          hideMenu();
        }
      }
    };

    const handleEscape = (e: KeyboardEvent) => {
      if (e.key === 'Escape') hideMenu();
    };

    // Delay listener to avoid closing immediately
    const timer = setTimeout(() => {
      document.addEventListener('click', handleClick, true);
      document.addEventListener('contextmenu', handleContextMenu);
      document.addEventListener('keydown', handleEscape);
    }, 0);

    return () => {
      clearTimeout(timer);
      document.removeEventListener('click', handleClick, true);
      document.removeEventListener('contextmenu', handleContextMenu);
      document.removeEventListener('keydown', handleEscape);
    };
  }, [menuState.isOpen, hideMenu, options.targetSelector]);

  return { menuState, showMenu, hideMenu, menuRef };
}
