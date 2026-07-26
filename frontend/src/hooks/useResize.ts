import { useState, useCallback, useRef, useEffect } from 'react';

interface UseResizeOptions {
  initialSize: number;
  minSize: number;
  maxSize: number;
  direction?: 'horizontal' | 'vertical';
  storageKey?: string;
}

export function useResize({ initialSize, minSize, maxSize, direction = 'horizontal', storageKey }: UseResizeOptions) {
  const getSaved = () => {
    if (!storageKey) return initialSize;
    try {
      return parseInt(localStorage.getItem(storageKey) ?? String(initialSize), 10);
    } catch {
      return initialSize;
    }
  };

  const [size, setSize] = useState(getSaved);
  const dragging = useRef(false);
  const startPos = useRef(0);
  const startSize = useRef(0);

  // Persist
  useEffect(() => {
    if (storageKey) {
      localStorage.setItem(storageKey, String(size));
    }
  }, [size, storageKey]);

  const onMouseDown = useCallback((e: React.MouseEvent) => {
    e.preventDefault();
    dragging.current = true;
    startPos.current = direction === 'horizontal' ? e.clientX : e.clientY;
    startSize.current = size;

    document.body.style.cursor = direction === 'horizontal' ? 'col-resize' : 'row-resize';
    document.body.style.userSelect = 'none';

    const handleMouseMove = (e: MouseEvent) => {
      if (!dragging.current) return;
      const current = direction === 'horizontal' ? e.clientX : e.clientY;
      const delta = current - startPos.current;
      setSize(Math.max(minSize, Math.min(maxSize, startSize.current + delta)));
    };

    const handleMouseUp = () => {
      dragging.current = false;
      document.body.style.cursor = '';
      document.body.style.userSelect = '';
      window.removeEventListener('mousemove', handleMouseMove);
      window.removeEventListener('mouseup', handleMouseUp);
    };

    window.addEventListener('mousemove', handleMouseMove);
    window.addEventListener('mouseup', handleMouseUp);
  }, [size, minSize, maxSize, direction]);

  return {
    size,
    setSize,
    onMouseDown,
    reset: () => setSize(initialSize),
  };
}
