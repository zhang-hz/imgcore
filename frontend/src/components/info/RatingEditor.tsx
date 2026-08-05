import { useEffect, useState } from 'react';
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
  // 色标本地高亮：点击后立即反馈（colorLabel 是静态 prop，仅靠它不会重渲染）
  const [localColor, setLocalColor] = useState<string | undefined>(colorLabel);

  // 审计 F04/F05：文件切换（props 变化）时重置本地状态，
  // 避免星级/色标滞留上一文件
  useEffect(() => {
    setRating(currentRating ?? 0);
    setLocalColor(colorLabel);
  }, [fileId, currentRating, colorLabel]);

  const handleRating = async (r: number) => {
    setRating(r);
    try {
      await filesApi.setRating(fileId, r);
    } catch (e) {
      // 审计 F04/F05：错误不再吞掉——上报并回滚，避免 UI 与后端状态分歧
      console.error('[RatingEditor] setRating failed:', e);
      setRating(currentRating ?? 0);
    }
  };

  const handleColor = async (c: string) => {
    // 再次点击已选色标 = 清除色标。契约：rating 不传（undefined → JSON 省略
    // → 后端不动评分）；colorLabel 显式 null 清除 / 字符串设置（audit high#1）
    const next = c === localColor ? undefined : c;
    setLocalColor(next);
    try {
      await filesApi.setRating(fileId, undefined, next ?? null);
    } catch (e) {
      console.error('[RatingEditor] setRating failed:', e);
      setLocalColor(colorLabel);
    }
  };

  return (
    <div className={styles.section} data-testid="rating-editor">
      <div className={styles.title}>Rating</div>
      <div className={styles.stars}>
        {[1, 2, 3, 4, 5].map((n) => (
          <button
            key={n}
            data-testid={`rating-star-${n}`}
            data-active={rating >= n}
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
            data-testid={`rating-color-${c}`}
            data-active={localColor === c}
            className={`${styles.colorBtn} ${localColor === c ? styles.colorBtnActive : ''}`}
            style={{ background: COLOR_MAP[c] }}
            onClick={() => handleColor(c)}
          />
        ))}
      </div>
    </div>
  );
}
