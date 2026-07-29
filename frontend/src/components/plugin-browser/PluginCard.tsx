import { useDraggable } from '@dnd-kit/core';
import { makeStyles } from '@fluentui/react-components';
import { usePluginStore } from '../../stores/usePluginStore';
import type { OperatorDescriptor } from '../../types/operator';

export interface PluginDragData {
  type: 'plugin'
  opId: string
  category: string
  icon: string
  displayName: string
}

interface PluginCardProps {
  plugin: OperatorDescriptor;
}

const useStyles = makeStyles({
  card: {
    display: 'flex',
    alignItems: 'center',
    gap: '8px',
    padding: '5px 8px',
    borderRadius: '4px',
    cursor: 'grab',
    marginBottom: '1px',
    ':hover': { background: 'var(--neutralBg3)' },
    '&.dragging': { opacity: 0.5 },
  },
  icon: {
    width: '20px',
    height: '20px',
    borderRadius: '2px',
    display: 'flex',
    alignItems: 'center',
    justifyContent: 'center',
    fontSize: '12px',
    flexShrink: 0,
  },
  name: { fontSize: '12px', fontWeight: 500, flex: 1, color: 'var(--neutralFg1)', whiteSpace: 'nowrap', overflow: 'hidden', textOverflow: 'ellipsis' },
  category: { fontSize: '7px', color: 'var(--neutralFg3)', padding: '1px 4px', background: 'var(--neutralBg3)', borderRadius: '2px' },
  handle: { fontSize: '10px', color: 'var(--neutralFg4)', cursor: 'grab', opacity: 0, '.card:hover &': { opacity: 1 } },
});

export function PluginCard({ plugin }: PluginCardProps) {
  const styles = useStyles();
  const selectedPluginId = usePluginStore((s) => s.selectedPluginId);
  const selectPlugin = usePluginStore((s) => s.selectPlugin);
  const selected = selectedPluginId === plugin.id;

  const { attributes, listeners, setNodeRef, isDragging } = useDraggable({
    id: `plugin-${plugin.id}`,
    data: { type: 'plugin', opId: plugin.id, displayName: plugin.display_name, category: plugin.category, icon: plugin.icon },
  });

  // Native HTML5 drag support (compatible with React Flow's onDrop handler)
  const handleDragStart = (e: React.DragEvent) => {
    e.dataTransfer.setData('application/plugin', JSON.stringify({
      type: 'plugin',
      opId: plugin.id,
      displayName: plugin.display_name,
      category: plugin.category,
      icon: plugin.icon,
    }));
    e.dataTransfer.effectAllowed = 'copy';
  };

  return (
    <div
      ref={setNodeRef}
      className={`${styles.card} ${isDragging ? 'dragging' : ''} ${selected ? 'selected' : ''}`}
      style={selected ? { border: '1px solid #479ef5', background: 'rgba(71,158,245,0.06)' } : undefined}
      onClick={() => selectPlugin(selected ? null : plugin.id)}
      onDragStart={handleDragStart}
      draggable
      {...attributes}
      {...listeners}
      data-testid="plugin-card"
    >
      <div className={styles.icon} style={{ background: `${plugin.color}22`, color: plugin.color }}>
        {plugin.icon}
      </div>
      <span className={styles.name}>{plugin.display_name}</span>
      <span className={styles.category}>{plugin.category}</span>
      <span className={styles.handle}>⠿</span>
    </div>
  );
}
