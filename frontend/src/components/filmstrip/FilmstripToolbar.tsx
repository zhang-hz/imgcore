import { useCallback, useState } from 'react';
import { makeStyles } from '@fluentui/react-components';
import { useAppStore } from '../../stores/useAppStore';
import { useFilmstripStore } from '../../stores/useFilmstripStore';
import { filesApi } from '../../api/files';

const useStyles = makeStyles({
  toolbar: {
    display: 'flex',
    gap: 'var(--spacing-xs)',
    padding: '6px var(--spacing-m)',
    alignItems: 'center',
  },
  importBtn: {
    padding: '3px 10px',
    fontSize: 'var(--fontSizeCaption1)',
    background: 'var(--brandFg1)',
    color: 'var(--neutralFg1)',
    border: 'none',
    borderRadius: 'var(--radiusMedium)',
    cursor: 'pointer',
    fontWeight: 500,
    ':hover': { opacity: 0.9 },
  },
  clearBtn: {
    padding: '3px 8px',
    fontSize: 'var(--fontSizeCaption1)',
    background: 'transparent',
    color: 'var(--neutralFg2)',
    border: 'none',
    borderRadius: 'var(--radiusMedium)',
    cursor: 'pointer',
    ':hover': { background: 'var(--neutralBg3)' },
  },
  spacer: { flex: 1 },
  sortBtn: {
    padding: '3px 8px',
    fontSize: 'var(--fontSizeCaption1)',
    background: 'transparent',
    color: 'var(--neutralFg2)',
    border: 'none',
    borderRadius: 'var(--radiusMedium)',
    cursor: 'pointer',
    display: 'flex',
    alignItems: 'center',
    gap: 'var(--spacing-xs)',
    ':hover': { background: 'var(--neutralBg3)' },
  },
});

export function FilmstripToolbar() {
  const styles = useStyles();
  const addFilePaths = useAppStore((s) => s.addFilePaths);
  const removeFilesById = useAppStore((s) => s.removeFilesById);
  const selectedFileIds = useAppStore((s) => s.selectedFileIds);
  const sortBy = useFilmstripStore((s) => s.sortBy);
  const setSort = useFilmstripStore((s) => s.setSort);

  const [importing, _setImporting] = useState(false);

  const handleImport = useCallback(async () => {
    try {
      const paths = await filesApi.openDialog(true);
      if (paths.length > 0) {
        await addFilePaths(paths);
      }
    } catch {
      // Dialog cancelled or API error
    }
  }, [addFilePaths]);

  const handleClear = useCallback(() => {
    if (selectedFileIds.size > 0) {
      removeFilesById(Array.from(selectedFileIds));
    }
  }, [selectedFileIds, removeFilesById]);

  const toggleSort = useCallback(() => {
    setSort(sortBy, 'asc');
  }, [sortBy, setSort]);

  return (
    <div className={styles.toolbar} data-testid="filmstrip-toolbar">
      <button className={styles.importBtn} onClick={handleImport} disabled={importing} data-testid="toolbar-import">
        📂 Import
      </button>
      <button className={styles.clearBtn} onClick={handleClear} data-testid="toolbar-clear" disabled={selectedFileIds.size === 0}>
        Clear
      </button>
      <div className={styles.spacer} />
      <button className={styles.sortBtn} onClick={toggleSort}>
        Sort ▾
      </button>
    </div>
  );
}
