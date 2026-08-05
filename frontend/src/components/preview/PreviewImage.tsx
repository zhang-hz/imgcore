import { makeStyles, tokens } from '@fluentui/react-components';
import type { FunctionComponent, CSSProperties } from 'react';

const useStyles = makeStyles({
  container: {
    display: 'flex',
    alignItems: 'center',
    justifyContent: 'center',
    flexDirection: 'column',
    width: '100%',
    height: '100%',
  },
  loading: {
    display: 'flex',
    alignItems: 'center',
    justifyContent: 'center',
    flexDirection: 'column',
    gap: tokens.spacingVerticalSNudge,
    color: tokens.colorNeutralForeground2,
  },
  error: {
    display: 'flex',
    alignItems: 'center',
    justifyContent: 'center',
    color: tokens.colorPaletteRedForeground1,
    fontSize: tokens.fontSizeBase200,
    padding: tokens.spacingVerticalL,
  },
  spinner: {
    display: 'inline-block',
    width: '24px',
    height: '24px',
    border: '2px solid var(--neutralStroke1)',
    borderTopColor: 'var(--brandFg1)',
    borderRadius: '50%',
    animation: 'spin 0.6s linear infinite',
  },
});

export type PreviewImageState = 'idle' | 'loading' | 'loaded' | 'error';
export type FitMode = 'fit' | 'fill' | 'original';

export interface PreviewImageProps {
  state: PreviewImageState;
  imageUrl: string | null;
  alt?: string;
  zoom?: number;
  fitMode?: FitMode;
  /** F07：中键拖拽平移偏移（仅 original 模式生效） */
  pan?: { x: number; y: number };
}

export const PreviewImage: FunctionComponent<PreviewImageProps> = ({
  state,
  imageUrl,
  alt,
  zoom = 1,
  fitMode = 'fit',
  pan = { x: 0, y: 0 },
}) => {
  const styles = useStyles();

  if (state === 'loading') {
    return (
      <div className={styles.loading} data-testid="preview-loading">
        <div className={styles.spinner} />
        <span style={{ opacity: 0.5 }}>Computing preview...</span>
      </div>
    );
  }

  if (state === 'error') {
    return (
      <div className={styles.error} data-testid="preview-error">
        Preview failed
      </div>
    );
  }

  if (state === 'loaded' && imageUrl) {
    const imageStyle: CSSProperties =
      fitMode === 'fit'
        ? { maxWidth: '100%', maxHeight: '100%', objectFit: 'contain' }
        : fitMode === 'fill'
          ? { width: '100%', height: '100%', objectFit: 'fill' }
          : { transform: `translate(${pan.x}px, ${pan.y}px) scale(${zoom})`, transformOrigin: 'top left' };

    return (
      <img
        src={imageUrl}
        style={imageStyle}
        data-testid="preview-img"
        alt={alt ?? 'Preview'}
      />
    );
  }

  // idle state — no content to show
  return null;
};
