import { memo } from 'react';
import { Handle, Position, type Node, type NodeProps } from '@xyflow/react';
import { makeStyles, shorthands } from '@fluentui/react-components';

/**
 * Data shape expected inside each node rendered by DagNode.
 * Compatible with both PipelineNode and OperatorInstance shapes.
 */
export interface DagNodeData extends Record<string, unknown> {
  label?: string;
  op_id?: string;
  opId?: string;
  enabled?: boolean;
  params?: Record<string, unknown>;
  state?: { status?: string; progress?: number; message?: string };
}

export type DagNodeType = Node<DagNodeData, 'dagNode'>;

const useStyles = makeStyles({
  node: {
    minWidth: '136px',
    padding: '8px 14px 8px 18px',
    borderRadius: '8px',
    background: '#1f1f1f',
    ...shorthands.border('1.5px', 'solid', '#4a4a4a'),
    boxShadow: '0 2px 8px rgba(0,0,0,0.3)',
    position: 'relative',
    '&.selected': {
      ...shorthands.borderColor('#479ef5'),
      boxShadow: '0 0 0 3px rgba(71,158,245,0.12), 0 4px 16px rgba(0,0,0,0.4)',
    },
    '&.disabled': { opacity: 0.4 },
  },
  header: { display: 'flex', alignItems: 'center', gap: '6px' },
  iconDot: {
    width: '10px',
    height: '10px',
    borderRadius: '3px',
    flexShrink: 0,
  },
  name: {
    fontSize: '12px',
    fontWeight: 600,
    color: '#f5f5f5',
    whiteSpace: 'nowrap',
  },
  type: {
    fontSize: '9px',
    color: '#505050',
    paddingLeft: '16px',
    marginTop: '1px',
  },
  statusDot: {
    position: 'absolute',
    bottom: '6px',
    right: '6px',
    width: '7px',
    height: '7px',
    borderRadius: '50%',
  },
  statusDotPulse: {
    animationName: {
      '0%': { opacity: 0.5 },
      '50%': { opacity: 1 },
      '100%': { opacity: 0.5 },
    },
    animationDuration: '1s',
    animationIterationCount: 'infinite',
  },
  badge: {
    position: 'absolute',
    top: '-4px',
    right: '-4px',
    fontSize: '7px',
    padding: '1px 4px',
    borderRadius: '3px',
    background: 'rgba(71,158,245,0.12)',
    color: '#479ef5',
  },
});

const STATUS_COLORS: Record<string, string> = {
  idle: '#4a4a4a',
  computing: '#479ef5',
  done: '#54b054',
  error: '#d13447',
};

function DagNodeInner({ data, selected }: NodeProps<DagNodeType>) {
  const styles = useStyles();
  const node = data;
  const nodeState: string =
    typeof node.state === 'object' && node.state !== null
      ? node.state.status ?? 'idle'
      : 'idle';
  const displayId = node.op_id ?? node.opId ?? '';

  return (
    <div
      className={`${styles.node} ${selected ? 'selected' : ''} ${node.enabled === false ? 'disabled' : ''}`}
      data-testid="dag-node"
    >
      {/* Input handle */}
      <Handle
        type="target"
        position={Position.Left}
        style={{
          width: 12,
          height: 12,
          background: '#1f1f1f',
          border: '2px solid #54b054',
          borderRadius: '50%',
        }}
      />

      <div className={styles.header}>
        <div className={styles.iconDot} style={{ background: '#479ef5' }} />
        <span className={styles.name}>{node.label ?? displayId}</span>
      </div>
      <div className={styles.type}>{displayId}</div>

      {/* Status dot */}
      <div
        className={`${styles.statusDot} ${nodeState === 'computing' ? styles.statusDotPulse : ''}`}
        style={{
          background: STATUS_COLORS[nodeState] ?? '#4a4a4a',
        }}
      />

      {/* Badge */}
      <div className={styles.badge}>
        {displayId ? displayId.split(':').pop() : ''}
      </div>

      {/* Output handle */}
      <Handle
        type="source"
        position={Position.Right}
        style={{
          width: 12,
          height: 12,
          background: '#1f1f1f',
          border: '2px solid #479ef5',
          borderRadius: '50%',
        }}
      />
    </div>
  );
}

export const DagNodeComponent = memo(DagNodeInner);

// Backward-compatible re-export for existing consumers
// eslint-disable-next-line react-refresh/only-export-components
export { DagNodeComponent as DagNode };
