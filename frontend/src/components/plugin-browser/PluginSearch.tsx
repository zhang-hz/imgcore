import { useCallback } from 'react';
import { makeStyles } from '@fluentui/react-components';
import { usePluginStore } from '../../stores/usePluginStore';

const useStyles = makeStyles({
  searchBar: { padding: '6px 12px' },
  input: {
    width: '100%', height: '26px', padding: '0 8px', fontSize: '10px',
    background: '#1f1f1f', color: '#f5f5f5', border: '1px solid #383838',
    borderRadius: '4px', outline: 'none', boxSizing: 'border-box',
    '::placeholder': { color: '#505050' },
    ':focus': { border: '1px solid #479ef5' },
  },
});

export function PluginSearch() {
  const styles = useStyles();
  const setSearch = usePluginStore((s) => s.setSearch);

  const handleSearch = useCallback((() => {
    let timer: ReturnType<typeof setTimeout> | null = null;
    return (e: React.ChangeEvent<HTMLInputElement>) => {
      if (timer) clearTimeout(timer);
      timer = setTimeout(() => setSearch(e.target.value), 300);
    };
  })(), [setSearch]);

  return (
    <div className={styles.searchBar}>
      <input className={styles.input} type="text" placeholder="Search plugins..." onChange={handleSearch} />
    </div>
  );
}
