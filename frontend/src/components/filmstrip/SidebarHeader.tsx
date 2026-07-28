import { makeStyles } from '@fluentui/react-components';
import { useAppStore } from '../../stores/useAppStore';

const useStyles = makeStyles({
  header: {
    height: '32px',
    display: 'flex',
    alignItems: 'center',
    justifyContent: 'space-between',
    padding: '0 var(--spacing-l)',
    borderBottom: '1px solid var(--neutralStroke1)',
  },
  title: {
    fontSize: 'var(--fontSizeCaption1)',
    fontWeight: 600,
    textTransform: 'uppercase',
    color: 'var(--neutralFg3)',
    letterSpacing: '0.5px',
  },
  count: {
    fontSize: '9px',
    color: 'var(--neutralFg4)',
  },
});

export function SidebarHeader() {
  const styles = useStyles();
  const count = useAppStore((s) => s.files.length);

  return (
    <div className={styles.header} data-testid="sidebar-header">
      <span className={styles.title}>LIBRARY</span>
      <span className={styles.count}>{count} images</span>
    </div>
  );
}
