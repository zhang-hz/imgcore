import { useCallback, useRef, useState, useEffect } from 'react';
import { makeStyles, tokens } from '@fluentui/react-components';

interface SplitterProps {
  direction?: 'horizontal' | 'vertical';
  onResize: (delta: number) => void;
}

const useStyles = makeStyles({
  splitter: {
    flexShrink: 0,
    position: 'relative',
    zIndex: 10,
    ':hover': {
      '::after': {
        content: '""',
        position: 'absolute',
        background: `rgba(71, 158, 245, 0.3)`,
      },
    },
    ':active': {
      backgroundColor: tokens.colorNeutralStroke1Pressed,
    },
  },
  horizontal: {
    width: '4px',
    cursor: 'col-resize',
    '::after': {
      display: 'block',
      content: '""',
      width: '4px',
      height: '100%',
      top: 0,
      left: 0,
    },
  },
  vertical: {
    height: '4px',
    cursor: 'row-resize',
    '::after': {
      display: 'block',
      content: '""',
      height: '4px',
      width: '100%',
      top: 0,
      left: 0,
    },
  },
});

export function Splitter({ direction = 'horizontal', onResize }: SplitterProps) {
  const styles = useStyles();
  const startPos = useRef(0);
  const [isDragging, setIsDragging] = useState(false);

  const handleMouseDown = useCallback(
    (e: React.MouseEvent) => {
      e.preventDefault();
      startPos.current = direction === 'horizontal' ? e.clientX : e.clientY;
      document.body.style.cursor =
        direction === 'horizontal' ? 'col-resize' : 'row-resize';
      document.body.style.userSelect = 'none';
      setIsDragging(true);
    },
    [direction],
  );

  useEffect(() => {
    if (!isDragging) return;

    const handleMouseMove = (e: MouseEvent) => {
      const current = direction === 'horizontal' ? e.clientX : e.clientY;
      onResize(current - startPos.current);
      startPos.current = current;
    };

    const handleMouseUp = () => {
      setIsDragging(false);
      document.body.style.cursor = '';
      document.body.style.userSelect = '';
    };

    window.addEventListener('mousemove', handleMouseMove);
    window.addEventListener('mouseup', handleMouseUp);
    return () => {
      window.removeEventListener('mousemove', handleMouseMove);
      window.removeEventListener('mouseup', handleMouseUp);
      document.body.style.cursor = '';
      document.body.style.userSelect = '';
    };
  }, [isDragging, direction, onResize]);

  const className = `${styles.splitter} ${direction === 'horizontal' ? styles.horizontal : styles.vertical}`;

  return <div className={className} onMouseDown={handleMouseDown} data-testid="splitter" />;
}
