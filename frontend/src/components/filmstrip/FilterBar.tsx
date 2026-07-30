import { useCallback, useEffect, useRef, useState } from 'react';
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

  // Controlled input local state
  const [localValue, setLocalValue] = useState(filterText);
  const timerRef = useRef<ReturnType<typeof setTimeout> | null>(null);

  // Sync external changes (e.g., clear button in toolbar)
  useEffect(() => {
    setLocalValue(filterText);
  }, [filterText]);

  // Cleanup timer on unmount
  useEffect(() => {
    return () => {
      if (timerRef.current) clearTimeout(timerRef.current);
    };
  }, []);

  // Debounced search with local state update
  const handleSearch = useCallback((e: React.ChangeEvent<HTMLInputElement>) => {
    const val = e.target.value;
    setLocalValue(val);
    if (timerRef.current) clearTimeout(timerRef.current);
    timerRef.current = setTimeout(() => setFilter(val), 300);
  }, [setFilter]);

  return (
    <div className={styles.filterBar} data-testid="filter-bar">
      <input
        className={styles.searchInput}
        type="text"
        placeholder="Filter images..."
        value={localValue}
        onChange={handleSearch}
        data-testid="filter-search"
      />
      <select
        className={styles.typeSelect}
        value={filterType}
        onChange={(e) => setFilterType(e.target.value as 'all' | 'image' | 'raw')}
        data-testid="filter-type-select"
      >
        <option value="all">All</option>
        <option value="image">Image</option>
        <option value="raw">RAW</option>
      </select>
    </div>
  );
}
