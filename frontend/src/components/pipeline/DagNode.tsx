import { makeStyles, mergeClasses, tokens, Text, shorthands } from '@fluentui/react-components';
import { Handle, Position, type Node, type NodeProps } from '@xyflow/react';
import type { FunctionComponent } from 'react';

/**
 * Data shape expected inside each node rendered by DagNode.
 * Must extend Record<string, unknown> to satisfy React Flow v12's Node constraint.
 */
export interface DagNodeData extends Record<string, unknown> {
  opId: string;
  label?: string;
  enabled: boolean;
  params?: Record<string, unknown>;
}

export type DagNodeType = Node<DagNodeData, 'operator'>;

const useStyles = makeStyles({
  root: {
    background: tokens.colorNeutralBackground1,
    border: `1px solid ${tokens.colorNeutralStroke1}`,
    borderRadius: tokens.borderRadiusMedium,
    padding: `${tokens.spacingVerticalXS} ${tokens.spacingHorizontalS}`,
    minWidth: '140px',
    fontSize: tokens.fontSizeBase200,
    cursor: 'pointer',
    boxShadow: tokens.shadow4,
    '&:hover': {
      ...shorthands.borderColor(tokens.colorNeutralStroke1Hover),
      boxShadow: tokens.shadow8,
    },
  },
  selected: {
    ...shorthands.borderColor(tokens.colorBrandStroke1),
    boxShadow: `0 0 0 1px ${tokens.colorBrandStroke1}, ${tokens.shadow8}`,
  },
  header: {
    display: 'flex',
    alignItems: 'center',
    gap: tokens.spacingHorizontalXS,
    paddingBottom: tokens.spacingVerticalXXS,
    borderBottom: `1px solid ${tokens.colorNeutralStroke2}`,
    marginBottom: tokens.spacingVerticalXXS,
  },
  name: {
    fontWeight: tokens.fontWeightSemibold,
    fontSize: tokens.fontSizeBase200,
    flex: 1,
  },
  params: {
    fontSize: tokens.fontSizeBase100,
    color: tokens.colorNeutralForeground2,
  },
  paramRow: {
    display: 'flex',
    justifyContent: 'space-between',
    gap: tokens.spacingHorizontalXS,
  },
  paramLabel: {
    color: tokens.colorNeutralForeground3,
  },
  paramValue: {
    color: tokens.colorNeutralForeground1,
    textAlign: 'right',
  },
  handle: {
    width: '8px',
    height: '8px',
    border: `2px solid ${tokens.colorBrandStroke1}`,
    background: tokens.colorNeutralBackground1,
  },
});

export const DagNode: FunctionComponent<NodeProps<DagNodeType>> = ({ data, selected }) => {
  const styles = useStyles();
  const label = data.label ?? data.opId;
  const params = data.params ?? {};

  return (
    <div className={mergeClasses(styles.root, selected && styles.selected)}>
      <Handle type="target" position={Position.Left} className={styles.handle} />
      <div className={styles.header}>
        <Text className={styles.name}>{label}</Text>
      </div>
      {Object.entries(params).slice(0, 3).map(([key, value]) => (
        <div key={key} className={styles.paramRow}>
          <span className={styles.paramLabel}>{key}:</span>
          <span className={styles.paramValue}>
            {typeof value === 'number' ? value.toFixed(2) : String(value).slice(0, 10)}
          </span>
        </div>
      ))}
      {Object.keys(params).length > 3 && (
        <div className={styles.params}>+{Object.keys(params).length - 3} more</div>
      )}
      <Handle type="source" position={Position.Right} className={styles.handle} />
    </div>
  );
};
