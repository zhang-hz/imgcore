import { useCallback, useRef } from 'react';
import { makeStyles } from '@fluentui/react-components';
import { usePluginStore } from '../../stores/usePluginStore';

const useStyles = makeStyles({
  searchBar: { padding: '6px 12px' },
  input: {
    width: '100%', height: '26px', padding: '0 8px', fontSize: '10px',
    background: 'var(--neutralBg2)', color: 'var(--neutralFg1)', border: '1px solid var(--neutralStroke1)',
    borderRadius: '4px', outline: 'none', boxSizing: 'border-box',
    '::placeholder': { color: 'var(--neutralFg4)' },
    ':focus': { border: '1px solid var(--brandFg1)' },
  },
});

export function PluginSearch() {
  const styles = useStyles();
  const setSearch = usePluginStore((s) => s.setSearch);

  const timerRef = useRef<ReturnType<typeof setTimeout> | null>(null);
  const handleSearch = useCallback((e: React.ChangeEvent<HTMLInputElement>) => {
    const value = e.target.value;
    if (timerRef.current) clearTimeout(timerRef.current);
    timerRef.current = setTimeout(() => setSearch(value), 300);
  }, [setSearch]);

  return (
    <div className={styles.searchBar} data-testid="plugin-search">
      <input className={styles.input} type="text" placeholder="Search plugins..." onChange={handleSearch} />
    </div>
  );
}
