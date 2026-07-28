import { useCallback, useRef } from 'react';
import { makeStyles } from '@fluentui/react-components';
import { useFilmstripStore } from '../../stores/useFilmstripStore';

const useStyles = makeStyles({
  filterBar: {
    display: 'flex',
    gap: '6px',
    padding: '6px var(--spacing-m)',
    alignItems: 'center',
  },
  searchInput: {
    flex: 1,
    height: '26px',
    padding: '0 8px',
    fontSize: 'var(--fontSizeCaption1)',
    background: 'var(--neutralBg2)',
    color: 'var(--neutralFg1)',
    border: '1px solid var(--neutralStroke1)',
    borderRadius: 'var(--radiusMedium)',
    outline: 'none',
  },
  typeSelect: {
    width: '80px',
    height: '26px',
    fontSize: 'var(--fontSizeCaption1)',
    background: 'var(--neutralBg2)',
    color: 'var(--neutralFg2)',
    border: '1px solid var(--neutralStroke1)',
    borderRadius: 'var(--radiusMedium)',
    padding: '0 4px',
    outline: 'none',
  },
});

export function FilterBar() {
  const styles = useStyles();
  const filterText = useFilmstripStore((s) => s.filterText);
  const filterType = useFilmstripStore((s) => s.filterType);
  const setFilter = useFilmstripStore((s) => s.setFilter);
  const setFilterType = useFilmstripStore((s) => s.setFilterType);

  // Debounced search
  const timerRef = useRef<ReturnType<typeof setTimeout> | null>(null);
  const handleSearch = useCallback((e: React.ChangeEvent<HTMLInputElement>) => {
    const value = e.target.value;
    if (timerRef.current) clearTimeout(timerRef.current);
    timerRef.current = setTimeout(() => setFilter(value), 300);
  }, [setFilter]);

  return (
    <div className={styles.filterBar} data-testid="filter-bar">
      <input
        className={styles.searchInput}
        type="text"
        placeholder="Search..."
        defaultValue={filterText}
        onChange={handleSearch}
        data-testid="filter-search"
      />
      <select
        className={styles.typeSelect}
        value={filterType}
        onChange={(e) => setFilterType(e.target.value as 'all' | 'image' | 'raw')}
      >
        <option value="all">All</option>
        <option value="image">Image</option>
        <option value="raw">RAW</option>
      </select>
    </div>
  );
}
