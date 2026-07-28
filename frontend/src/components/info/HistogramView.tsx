import { useEffect, useRef } from 'react';
import { makeStyles } from '@fluentui/react-components';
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

  useEffect(() => {
    let cancelled = false;
    filesApi.histogram(fileId).then((data) => {
      if (cancelled || !canvasRef.current) return;
      drawHistogram(canvasRef.current, data);
    }).catch(() => {});

    return () => { cancelled = true; };
  }, [fileId]);

  return (
    <div className={styles.section} data-testid="histogram-view">
      <div className={styles.title}>Histogram</div>
      <canvas ref={canvasRef} className={styles.canvas} width={200} height={60} />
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
