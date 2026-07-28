import { useState } from 'react';
import { makeStyles } from '@fluentui/react-components';
import { filesApi } from '../../api/files';

interface RatingEditorProps {
  fileId: string;
  currentRating?: number;
  colorLabel?: string;
}

const COLOR_LABELS = ['red', 'yellow', 'green', 'blue', 'purple'];

const useStyles = makeStyles({
  section: { marginBottom: 'var(--spacing-l)' },
  title: {
    fontSize: 'var(--fontSizeCaption1)',
    fontWeight: 600,
    color: 'var(--neutralFg3)',
    textTransform: 'uppercase',
    marginBottom: 'var(--spacing-xs)',
  },
  stars: { display: 'flex', gap: 'var(--spacing-xxs)', marginBottom: 'var(--spacing-s)' },
  star: {
    fontSize: '14px',
    cursor: 'pointer',
    color: 'var(--neutralFg4)',
    border: 'none',
    background: 'transparent',
    padding: 0,
  },
  starActive: { color: 'var(--warningFg)' },
  colors: { display: 'flex', gap: 'var(--spacing-xs)' },
  colorBtn: { width: '16px', height: '16px', borderRadius: '50%', cursor: 'pointer', border: '2px solid transparent' },
  colorBtnActive: { border: '2px solid var(--neutralFg1)' },
});

const COLOR_MAP: Record<string, string> = {
  red: '#ef4444', yellow: '#eab308', green: '#22c55e', blue: '#3b82f6', purple: '#a855f7',
};

export function RatingEditor({ fileId, currentRating, colorLabel }: RatingEditorProps) {
  const styles = useStyles();
  const [rating, setRating] = useState(currentRating ?? 0);

  const handleRating = async (r: number) => {
    setRating(r);
    try { await filesApi.setRating(fileId, r); } catch { /* ignore */ }
  };

  return (
    <div className={styles.section} data-testid="rating-editor">
      <div className={styles.title}>Rating</div>
      <div className={styles.stars}>
        {[1, 2, 3, 4, 5].map((n) => (
          <button
            key={n}
            className={`${styles.star} ${rating >= n ? styles.starActive : ''}`}
            onClick={() => handleRating(n)}
          >
            ★
          </button>
        ))}
      </div>
      <div className={styles.colors}>
        {COLOR_LABELS.map((c) => (
          <div
            key={c}
            className={`${styles.colorBtn} ${colorLabel === c ? styles.colorBtnActive : ''}`}
            style={{ background: COLOR_MAP[c] }}
            onClick={() => filesApi.setRating(fileId, rating, c === colorLabel ? undefined : c)}
          />
        ))}
      </div>
    </div>
  );
}
