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

// ---------------------------------------------------------------------------
// 与后端 tone_curve 算子 LUT 的双向转换（审计 F04）
//
// 后端曲线参数（curve_r/curve_g/curve_b）是扁平 LUT 数字数组：长度 2..=256，
// 值域 [0,1]，lut[i] 是 x = i/(len-1) 处的采样值（apply_lut 按均匀索引线性
// 插值）。widget 内部以 {x,y} 控制点编辑——加载时 LUT → 控制点（抽稀），
// 编辑产出时控制点 → LUT（按 x 排序、均匀重采样）。
// ---------------------------------------------------------------------------

/** 后端 LUT 采样密度上限（schema maxItems=256，与 apply_lut 均匀索引一致） */
const LUT_SIZE = 256;
/** 加载抽稀上限：控制点过多不利于拖拽编辑 */
const MAX_CONTROL_POINTS = 32;

const clamp01 = (v: number) => Math.max(0, Math.min(1, v));
const round3 = (v: number) => Math.round(v * 1000) / 1000;

/** 折线插值：对采样 x 在控制点间线性插值；x 越界时不外推，取端点值平伸 */
const lerpY = (pts: CurvePoint[], x: number): number => {
  const last = pts.length - 1;
  let lo = 0;
  while (lo < last && pts[lo + 1].x <= x) lo++;
  const hi = Math.min(lo + 1, last);
  const span = pts[hi].x - pts[lo].x;
  const t = span > 0 ? (x - pts[lo].x) / span : 0;
  return pts[lo].y + (pts[hi].y - pts[lo].y) * Math.max(0, Math.min(1, t));
};

/** 扁平 LUT 数字数组 → 控制点（抽稀到 MAX_CONTROL_POINTS 个，保留首尾） */
export function lutToPoints(lut: number[] | null | undefined): CurvePoint[] {
  if (!Array.isArray(lut) || lut.length < 2) return [];
  // lut[i] 对应 x = i/(len-1)
  const lastIdx = lut.length - 1;
  const step = Math.max(1, Math.ceil(lastIdx / (MAX_CONTROL_POINTS - 1)));
  const pts: CurvePoint[] = [];
  for (let i = 0; i < lut.length; i += step) {
    pts.push({ x: round3(i / lastIdx), y: round3(clamp01(lut[i])) });
  }
  if (pts[pts.length - 1].x < 1) {
    pts.push({ x: 1, y: round3(clamp01(lut[lastIdx])) });
  }
  return pts;
}

/** 控制点 → 扁平 LUT 数字数组（按 x 排序、去重 x、均匀采样 LUT_SIZE 点） */
export function pointsToLut(points: CurvePoint[]): number[] {
  const sorted = [...points].sort((a, b) => a.x - b.x);
  // x 去重：拖拽重叠时保留后者（最新位置）
  const pts: CurvePoint[] = [];
  for (const p of sorted) {
    if (pts.length > 0 && pts[pts.length - 1].x === p.x) {
      pts[pts.length - 1] = p;
    } else {
      pts.push(p);
    }
  }
  if (pts.length < 2) return [0, 1];
  const lut: number[] = [];
  for (let i = 0; i < LUT_SIZE; i++) {
    lut.push(round3(clamp01(lerpY(pts, i / (LUT_SIZE - 1)))));
  }
  return lut;
}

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
    ctx.fillStyle = 'var(--neutralBg3, #292929)';
    ctx.fillRect(0, 0, w, h);

    // Grid lines
    ctx.strokeStyle = 'var(--neutralBg2, #1f1f1f)';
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
      ctx.strokeStyle = 'var(--brandFg1, #479ef5)';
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

    // Draw control points。
    // 拖拽点按引用匹配高亮：拖拽期间数组未排序（审计 F04），dragIndex 是
    // 原序索引，不能直接当排序后的索引用。
    const dragPoint = dragIndex !== null ? points[dragIndex] : null;
    for (let i = 0; i < sorted.length; i++) {
      const cx = padding + sorted[i].x * drawW;
      const cy = padding + drawH - sorted[i].y * drawH;
      const isDrag = dragPoint !== null && sorted[i] === dragPoint;
      ctx.beginPath();
      ctx.arc(cx, cy, isDrag ? 5 : 4, 0, Math.PI * 2);
      ctx.fillStyle = 'var(--brandFg1, #479ef5)';
      ctx.fill();
      ctx.strokeStyle = 'var(--neutralBg1, #141414)';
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
      // 拖拽期间不重排（审计 F04）：dragIndex 始终指向开始拖拽时的那个控制
      // 点，跨过其他点的 x 坐标也不会错位；排序由绘制端与 mouseUp 回传完成
      onChange(newPoints);
    },
    [dragIndex, points, disabled, getCanvasCoords, onChange],
  );

  const handleMouseUp = useCallback(() => {
    if (dragIndex !== null && !disabled) {
      // 拖拽结束：按 x 排序回传，保证数据按 x 有序的契约
      const sorted = [...points].sort((a, b) => a.x - b.x);
      onChange(sorted);
    }
    setDragIndex(null);
  }, [dragIndex, points, disabled, onChange]);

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
