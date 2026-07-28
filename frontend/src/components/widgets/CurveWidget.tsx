import { Label, makeStyles } from '@fluentui/react-components';
import type { FunctionComponent } from 'react';
import { useRef, useEffect, useCallback, useState } from 'react';

const useStyles = makeStyles({
  root: {
    display: 'flex',
    flexDirection: 'column',
    gap: '4px',
    width: '100%',
  },
  canvas: {
    width: '100%',
    height: '120px',
    borderRadius: '4px',
    cursor: 'crosshair',
    display: 'block',
  },
});

export interface CurvePoint {
  x: number; // 0-1
  y: number; // 0-1
}

export interface CurveWidgetProps {
  label: string;
  value: CurvePoint[];
  disabled?: boolean;
  onChange: (points: CurvePoint[]) => void;
}

const DEFAULT_CURVE: CurvePoint[] = [
  { x: 0, y: 0 },
  { x: 0.25, y: 0.25 },
  { x: 0.5, y: 0.5 },
  { x: 0.75, y: 0.75 },
  { x: 1, y: 1 },
];

export const CurveWidget: FunctionComponent<CurveWidgetProps> = ({
  label,
  value = DEFAULT_CURVE,
  disabled = false,
  onChange,
}) => {
  const styles = useStyles();
  const canvasRef = useRef<HTMLCanvasElement>(null);
  const [dragIndex, setDragIndex] = useState<number | null>(null);

  const points = value.length >= 2 ? value : DEFAULT_CURVE;

  const draw = useCallback(() => {
    const canvas = canvasRef.current;
    if (!canvas) return;
    const ctx = canvas.getContext('2d');
    if (!ctx) return;

    const rect = canvas.getBoundingClientRect();
    const dpr = window.devicePixelRatio || 1;
    canvas.width = rect.width * dpr;
    canvas.height = rect.height * dpr;
    ctx.scale(dpr, dpr);
    const w = rect.width;
    const h = rect.height;
    const padding = 10;
    const drawW = w - padding * 2;
    const drawH = h - padding * 2;

    // Clear
    ctx.clearRect(0, 0, w, h);

    // Background
    ctx.fillStyle = 'var(--color-bg-tertiary, #2e2e34)';
    ctx.fillRect(0, 0, w, h);

    // Grid lines
    ctx.strokeStyle = 'var(--color-canvas-grid, #252529)';
    ctx.lineWidth = 1;
    for (let i = 0; i <= 4; i++) {
      const x = padding + (drawW * i) / 4;
      const y = padding + (drawH * i) / 4;
      ctx.beginPath();
      ctx.moveTo(x, padding);
      ctx.lineTo(x, padding + drawH);
      ctx.stroke();
      ctx.beginPath();
      ctx.moveTo(padding, y);
      ctx.lineTo(padding + drawW, y);
      ctx.stroke();
    }

    // Diagonal guide line
    ctx.strokeStyle = 'rgba(255,255,255,0.1)';
    ctx.lineWidth = 1;
    ctx.setLineDash([4, 4]);
    ctx.beginPath();
    ctx.moveTo(padding, padding + drawH);
    ctx.lineTo(padding + drawW, padding);
    ctx.stroke();
    ctx.setLineDash([]);

    // Sort points by x
    const sorted = [...points].sort((a, b) => a.x - b.x);

    // Draw the curve (polyline connecting sorted points)
    if (sorted.length >= 2) {
      ctx.strokeStyle = 'var(--color-accent, #4a9eff)';
      ctx.lineWidth = 2;
      ctx.beginPath();
      ctx.moveTo(
        padding + sorted[0].x * drawW,
        padding + drawH - sorted[0].y * drawH,
      );
      for (let i = 1; i < sorted.length; i++) {
        ctx.lineTo(
          padding + sorted[i].x * drawW,
          padding + drawH - sorted[i].y * drawH,
        );
      }
      ctx.stroke();
    }

    // Draw control points
    for (let i = 0; i < sorted.length; i++) {
      const cx = padding + sorted[i].x * drawW;
      const cy = padding + drawH - sorted[i].y * drawH;
      ctx.beginPath();
      ctx.arc(cx, cy, dragIndex === i ? 5 : 4, 0, Math.PI * 2);
      ctx.fillStyle =
        dragIndex === i
          ? 'var(--color-accent-hover, #3a8eef)'
          : 'var(--color-accent, #4a9eff)';
      ctx.fill();
      ctx.strokeStyle = 'var(--color-bg-primary, #1a1a1e)';
      ctx.lineWidth = 2;
      ctx.stroke();
    }
  }, [points, dragIndex]);

  useEffect(() => {
    draw();
  }, [draw]);

  useEffect(() => {
    const handleResize = () => draw();
    window.addEventListener('resize', handleResize);
    return () => window.removeEventListener('resize', handleResize);
  }, [draw]);

  const getCanvasCoords = useCallback(
    (
      e: React.MouseEvent<HTMLCanvasElement>,
    ): { x: number; y: number } | null => {
      const canvas = canvasRef.current;
      if (!canvas) return null;
      const rect = canvas.getBoundingClientRect();
      const padding = 10;
      const drawW = rect.width - padding * 2;
      const drawH = rect.height - padding * 2;
      const mx = e.clientX - rect.left;
      const my = e.clientY - rect.top;
      const x = Math.max(0, Math.min(1, (mx - padding) / drawW));
      const y = Math.max(0, Math.min(1, (my - padding) / drawH));
      return {
        x: Math.round(x * 1000) / 1000,
        y: Math.round((1 - y) * 1000) / 1000,
      };
    },
    [],
  );

  const handleMouseDown = useCallback(
    (e: React.MouseEvent<HTMLCanvasElement>) => {
      if (disabled) return;
      const coords = getCanvasCoords(e);
      if (!coords) return;

      // Check if clicking near an existing point
      const threshold = 0.05;
      for (let i = 0; i < points.length; i++) {
        if (
          Math.abs(points[i].x - coords.x) < threshold &&
          Math.abs(points[i].y - coords.y) < threshold
        ) {
          setDragIndex(i);
          return;
        }
      }

      // Add new point
      const newPoints = [...points, coords].sort((a, b) => a.x - b.x);
      onChange(newPoints);
    },
    [points, disabled, getCanvasCoords, onChange],
  );

  const handleMouseMove = useCallback(
    (e: React.MouseEvent<HTMLCanvasElement>) => {
      if (dragIndex === null || disabled) return;
      const coords = getCanvasCoords(e);
      if (!coords) return;
      const newPoints = [...points];
      newPoints[dragIndex] = coords;
      onChange(newPoints.sort((a, b) => a.x - b.x));
    },
    [dragIndex, points, disabled, getCanvasCoords, onChange],
  );

  const handleMouseUp = useCallback(() => {
    setDragIndex(null);
  }, []);

  return (
    <div className={styles.root} data-testid="curve-widget">
      <Label size="small">{label}</Label>
      <canvas
        ref={canvasRef}
        className={styles.canvas}
        onMouseDown={handleMouseDown}
        onMouseMove={handleMouseMove}
        onMouseUp={handleMouseUp}
        onMouseLeave={handleMouseUp}
      />
    </div>
  );
};
