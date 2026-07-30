import { useState, useEffect, useRef } from 'react';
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
  const renameGroup = useFilmstripStore((s) => s.renameGroup);
  const removeGroup = useFilmstripStore((s) => s.removeGroup);
  const setGroupColor = useFilmstripStore((s) => s.setGroupColor);

  const [menuPos, setMenuPos] = useState<{ x: number; y: number; groupId: string } | null>(null);
  const menuRef = useRef<HTMLDivElement>(null);

  // Close menu on outside click
  useEffect(() => {
    if (!menuPos) return;
    const handler = (e: MouseEvent) => {
      if (menuRef.current && !menuRef.current.contains(e.target as Node)) {
        setMenuPos(null);
      }
    };
    document.addEventListener('mousedown', handler);
    return () => document.removeEventListener('mousedown', handler);
  }, [menuPos]);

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
          onContextMenu={(e: React.MouseEvent) => {
            e.preventDefault();
            setMenuPos({ x: e.clientX, y: e.clientY, groupId: group.id });
          }}
          data-testid={`group-chip-${group.id}`}
        >
          {group.color && <div className={styles.colorDot} style={{ background: group.color }} />}
          <span>{group.name}</span>
          <span className={styles.count}>{group.file_ids.length}</span>
        </div>
      ))}
      <button className={styles.addBtn} onClick={handleCreate} title="New group" data-testid="group-add">+</button>

      {menuPos && (
        <div ref={menuRef}
          style={{ position: 'fixed', left: menuPos.x, top: menuPos.y,
                   background: 'var(--neutralBg2)', border: '1px solid var(--neutralStroke2)',
                   borderRadius: '4px', padding: '4px 0', zIndex: 1000,
                   boxShadow: '0 4px 12px rgba(0,0,0,0.3)' }}>
          <button onClick={async () => {
            const name = prompt('New name:');
            if (name) { await renameGroup(menuPos.groupId, name); }
            setMenuPos(null);
          }} data-testid="ctx-group-rename"
          style={{ display: 'block', width: '100%', padding: '4px 16px', fontSize: '11px',
                   background: 'none', border: 'none', cursor: 'pointer', textAlign: 'left' }}>Rename</button>
          <button onClick={async () => {
            if (confirm('Delete this group?')) { await removeGroup(menuPos.groupId); }
            setMenuPos(null);
          }} data-testid="ctx-group-delete"
          style={{ display: 'block', width: '100%', padding: '4px 16px', fontSize: '11px',
                   background: 'none', border: 'none', cursor: 'pointer', textAlign: 'left' }}>Delete</button>
          <button onClick={async () => {
            const color = prompt('Color hex (e.g. #ff0000):');
            if (color) { await setGroupColor(menuPos.groupId, color); }
            setMenuPos(null);
          }} data-testid="ctx-group-color"
          style={{ display: 'block', width: '100%', padding: '4px 16px', fontSize: '11px',
                   background: 'none', border: 'none', cursor: 'pointer', textAlign: 'left' }}>Color</button>
        </div>
      )}
    </div>
  );
}
