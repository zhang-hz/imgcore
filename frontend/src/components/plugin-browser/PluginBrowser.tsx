import { makeStyles } from '@fluentui/react-components';
import { PluginSearch } from './PluginSearch';
import { PluginCard } from './PluginCard';
import { usePluginStore } from '../../stores/usePluginStore';
import { useAppStore } from '../../stores/useAppStore';
import { Spinner } from '../shared/Spinner';

const useStyles = makeStyles({
  container: {
    display: 'flex',
    flexDirection: 'column',
    flex: 1,
    minHeight: 0,
    borderTop: '1px solid var(--neutralStroke1)',
  },
  header: {
    height: '32px',
    display: 'flex',
    alignItems: 'center',
    justifyContent: 'space-between',
    padding: '0 16px',
    borderBottom: '1px solid var(--neutralStroke1)',
    background: 'var(--neutralBg2)',
  },
  title: { fontSize: '10px', fontWeight: 600, textTransform: 'uppercase', color: 'var(--neutralFg3)', letterSpacing: '0.5px' },
  count: { fontSize: '9px', color: 'var(--neutralFg4)' },
  list: {
    flex: 1,
    overflow: 'auto',
    padding: '4px 8px',
  },
  empty: {
    padding: '20px',
    textAlign: 'center',
    color: 'var(--neutralFg4)',
    fontSize: '10px',
  },
});

export function PluginBrowser() {
  const styles = useStyles();
  const plugins = usePluginStore((s) => s.filteredPlugins);
  const isLoading = usePluginStore((s) => s.isLoading);
  const mode = useAppStore((s) => s.mode);

  // Only show in develop mode
  if (mode !== 'develop') return null;

  return (
    <div className={styles.container} data-testid="plugin-browser">
      <div className={styles.header}>
        <span className={styles.title}>PLUGINS</span>
        <span className={styles.count}>{plugins.length}</span>
      </div>
      <PluginSearch />
      <div className={styles.list}>
        {isLoading ? (
          <div className={styles.empty}><Spinner /></div>
        ) : plugins.length === 0 ? (
          <div className={styles.empty}>No plugins found</div>
        ) : (
          plugins.map((plugin) => (
            <PluginCard key={plugin.id} plugin={plugin} />
          ))
        )}
      </div>
    </div>
  );
}
