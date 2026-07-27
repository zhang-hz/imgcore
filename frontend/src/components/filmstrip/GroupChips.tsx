import { makeStyles } from '@fluentui/react-components';
import { useFilmstripStore } from '../../stores/useFilmstripStore';

const useStyles = makeStyles({
  container: {
    padding: '4px 8px',
    display: 'flex',
    flexWrap: 'wrap',
    gap: '6px',
    borderTop: '1px solid var(--neutralStroke1)',
    background: 'var(--neutralBg1)',
  },
  chip: {
    display: 'flex',
    alignItems: 'center',
    gap: 'var(--spacing-xs)',
    padding: '4px 8px',
    background: 'var(--neutralBg3)',
    borderRadius: '10px',
    cursor: 'pointer',
    fontSize: '9px',
    color: 'var(--neutralFg2)',
    border: '1px solid transparent',
    ':hover': {
      border: '1px solid var(--neutralStroke2)',
    },
  },
  chipActive: {
    border: '1px solid var(--brandFg1)',
    background: 'rgba(71, 158, 245, 0.06)',
  },
  colorDot: {
    width: '5px',
    height: '5px',
    borderRadius: '50%',
    flexShrink: 0,
  },
  count: {
    color: 'var(--neutralFg4)',
    fontSize: '8px',
  },
  addBtn: {
    display: 'flex',
    alignItems: 'center',
    justifyContent: 'center',
    width: '22px',
    height: '22px',
    borderRadius: '10px',
    background: 'transparent',
    color: 'var(--neutralFg4)',
    border: '1px dashed var(--neutralFg4)',
    cursor: 'pointer',
    fontSize: '12px',
    ':hover': {
      color: 'var(--neutralFg2)',
      border: '1px dashed var(--neutralFg2)',
    },
  },
});

export function GroupChips() {
  const styles = useStyles();
  const groups = useFilmstripStore((s) => s.groups);
  const activeGroupId = useFilmstripStore((s) => s.activeGroupId);
  const createGroup = useFilmstripStore((s) => s.createGroup);
  const setActiveGroup = useFilmstripStore((s) => s.setActiveGroup);

  const handleCreate = async () => {
    const name = prompt('Group name:');
    if (name) await createGroup(name);
  };

  return (
    <div className={styles.container} data-testid="group-chips">
      {groups.map((group) => (
        <div
          key={group.id}
          className={`${styles.chip} ${activeGroupId === group.id ? styles.chipActive : ''}`}
          onClick={() => setActiveGroup(
            activeGroupId === group.id ? null : group.id,
          )}
        >
          {group.color && <div className={styles.colorDot} style={{ background: group.color }} />}
          <span>{group.name}</span>
          <span className={styles.count}>{group.file_ids.length}</span>
        </div>
      ))}
      <button className={styles.addBtn} onClick={handleCreate} title="New group">+</button>
    </div>
  );
}
