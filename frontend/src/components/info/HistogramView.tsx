import { useEffect, useRef, useState } from 'react';
import { makeStyles } from '@fluentui/react-components';
import { Skeleton } from '../shared/Skeleton';
import { filesApi } from '../../api/files';
import type { HistogramData } from '../../types/image';

interface HistogramViewProps { fileId: string }

const useStyles = makeStyles({
  section: { marginBottom: 'var(--spacing-l)' },
  title: {
    fontSize: 'var(--fontSizeCaption1)',
    fontWeight: 600,
    color: 'var(--neutralFg3)',
    textTransform: 'uppercase',
    marginBottom: 'var(--spacing-xs)',
  },
  canvas: { width: '100%', height: '60px', borderRadius: 'var(--radiusMedium)' },
});

const COLORS = { r: '#ef4444', g: '#22c55e', b: '#3b82f6', luminance: '#adadad' };

export function HistogramView({ fileId }: HistogramViewProps) {
  const styles = useStyles();
  const canvasRef = useRef<HTMLCanvasElement>(null);
  const [histogramData, setHistogramData] = useState<HistogramData | null>(null);
  const [isLoading, setIsLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    let cancelled = false;
    setIsLoading(true);
    setError(null);
    filesApi.histogram(fileId)
      .then((data) => {
        if (!cancelled) { setHistogramData(data); setIsLoading(false); }
      })
      .catch((err) => {
        if (!cancelled) { setError(err instanceof Error ? err.message : 'Failed to load histogram'); setIsLoading(false); }
      });
    return () => { cancelled = true; };
  }, [fileId]);

  useEffect(() => {
    if (!histogramData || !canvasRef.current) return;
    drawHistogram(canvasRef.current, histogramData);
  }, [histogramData]);

  if (isLoading) {
    return <div data-testid="histogram-loading"><Skeleton width={180} height={80} /></div>;
  }
  if (error) {
    return <div data-testid="histogram-error" style={{ padding: 8, fontSize: 10, color: 'var(--neutralFg2)' }}>{error}</div>;
  }
  if (!histogramData) return null;

  return (
    <div className={styles.section} data-testid="histogram-view">
      <div className={styles.title}>Histogram</div>
      <canvas ref={canvasRef} className={styles.canvas} width={200} height={60} data-testid="histogram-canvas" />
    </div>
  );
}

function drawHistogram(canvas: HTMLCanvasElement, data: HistogramData) {
  const ctx = canvas.getContext('2d');
  if (!ctx) return;
  const w = canvas.width;
  const h = canvas.height;
  ctx.clearRect(0, 0, w, h);

  const channels = [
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
      if (i === 0) {
        ctx.moveTo(x, y);
      } else {
        ctx.lineTo(x, y);
      }
    });
    ctx.stroke();
  }
  ctx.globalAlpha = 1;
}
