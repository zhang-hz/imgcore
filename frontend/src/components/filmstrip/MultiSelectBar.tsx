import { makeStyles } from '@fluentui/react-components';
import { useAppStore } from '../../stores/useAppStore';
import { useFilmstripStore } from '../../stores/useFilmstripStore';

const useStyles = makeStyles({
  bar: {
    display: 'flex',
    alignItems: 'center',
    gap: 'var(--spacing-s)',
    padding: '6px var(--spacing-m)',
    background: 'rgba(213, 153, 0, 0.06)',
    fontSize: 'var(--fontSizeCaption1)',
  },
  count: {
    color: 'var(--warningFg)',
    fontWeight: 500,
    flex: 1,
  },
  actionBtn: {
    padding: '2px 8px',
    fontSize: '9px',
    background: 'transparent',
    color: 'var(--brandFg1)',
    border: '1px solid var(--brandFg1)',
    borderRadius: 'var(--radiusMedium)',
    cursor: 'pointer',
    ':hover': { background: 'rgba(71, 158, 245, 0.08)' },
  },
});

export function MultiSelectBar() {
  const styles = useStyles();
  const selectedFileIds = useAppStore((s) => s.selectedFileIds);
  const sendToBatch = useAppStore((s) => s.sendToBatch);

  if (selectedFileIds.size === 0) return null;

  return (
    <div className={styles.bar} data-testid="multi-select-bar">
      <span className={styles.count}>{selectedFileIds.size} images selected</span>
      <button className={styles.actionBtn} onClick={() => {
        const name = prompt(`Group for ${selectedFileIds.size} files:`);
        if (name) {
          const store = useFilmstripStore.getState();
          const existing = store.groups.find(g => g.name === name);
          const ids = Array.from(selectedFileIds);
          if (existing) {
            store.addFilesToGroup(existing.id, ids);
          } else {
            store.createGroup(name).then(() => {
              const created = useFilmstripStore.getState().groups.find(g => g.name === name);
              if (created) store.addFilesToGroup(created.id, ids);
            });
          }
        }
      }} data-testid="multi-select-group">
        Group
      </button>
      <button className={styles.actionBtn} onClick={sendToBatch} data-testid="send-to-batch">
        Batch
      </button>
    </div>
  );
}
