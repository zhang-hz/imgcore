import { useCallback } from 'react';
import { makeStyles } from '@fluentui/react-components';
import { useAppStore } from '../../stores/useAppStore';
import { filesApi } from '../../api/files';

const useStyles = makeStyles({
  container: {
    display: 'flex',
    flexDirection: 'column',
    alignItems: 'center',
    justifyContent: 'center',
    padding: '24px var(--spacing-l)',
    gap: 'var(--spacing-m)',
  },
  icon: { fontSize: '32px', opacity: 0.5 },
  text: {
    fontSize: '11px',
    color: 'var(--neutralFg4)',
    textAlign: 'center',
    lineHeight: 1.6,
  },
  importBtn: {
    padding: '6px var(--spacing-l)',
    fontSize: '11px',
    background: 'var(--brandFg1)',
    color: 'var(--neutralFg1)',
    border: 'none',
    borderRadius: 'var(--radiusMedium)',
    cursor: 'pointer',
    fontWeight: 500,
    ':hover': { opacity: 0.9 },
  },
});

export function FilmstripEmptyState() {
  const styles = useStyles();
  const addFilePaths = useAppStore((s) => s.addFilePaths);

  const handleImport = useCallback(async () => {
    try {
      const paths = await filesApi.openDialog(true);
      if (paths.length > 0) await addFilePaths(paths);
    } catch { /* dialog cancelled */ }
  }, [addFilePaths]);

  return (
    <div className={styles.container} data-testid="filmstrip-empty">
      <div className={styles.icon}>📂</div>
      <div className={styles.text}>
        Import images to get started
        <br />
        Click Import or drag files here
      </div>
      <button className={styles.importBtn} onClick={handleImport}>
        Import Images
      </button>
    </div>
  );
}
