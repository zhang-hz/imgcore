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
  const loadFiles = useAppStore((s) => s.loadFiles);
  const removeFilesById = useAppStore((s) => s.removeFilesById);
  const selectedFileIds = useAppStore((s) => s.selectedFileIds);
  const sortBy = useFilmstripStore((s) => s.sortBy);
  const sortOrder = useFilmstripStore((s) => s.sortOrder);
  const setSort = useFilmstripStore((s) => s.setSort);

  const [importing, setImporting] = useState(false);

  const handleImport = useCallback(async () => {
    // F03：导入期间 importing=true 驱动按钮禁用（死状态接线）；失败/取消
    // 也复位，避免按钮永久禁用
    setImporting(true);
    try {
      const ids = await filesApi.openDialog(true);
      if (ids.length > 0) {
        // F05/F09：openDialog 已把所选文件加入图库并持久化；返回值是新增
        // 条目 id 列表而非路径——不再回灌 files_add（会把 UUID 当路径制造
        // 幻影条目），改为直接刷新列表。
        await loadFiles();
      }
    } catch {
      // Dialog cancelled or API error
    } finally {
      setImporting(false);
    }
  }, [loadFiles]);

  const handleClear = useCallback(() => {
    if (selectedFileIds.size > 0) {
      removeFilesById(Array.from(selectedFileIds));
    }
  }, [selectedFileIds, removeFilesById]);

  const toggleSort = useCallback(() => {
    // F03：Sort 按钮切换方向（同字段 asc↔desc），不再恒重置为升序
    setSort(sortBy, sortOrder === 'asc' ? 'desc' : 'asc');
  }, [sortBy, sortOrder, setSort]);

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
