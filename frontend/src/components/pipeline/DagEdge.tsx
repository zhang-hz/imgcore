import { memo } from 'react';
import { BaseEdge, getBezierPath, type EdgeProps } from '@xyflow/react';
import { makeStyles } from '@fluentui/react-components';

const useStyles = makeStyles({
  edgePath: {
    strokeWidth: 2.5,
    stroke: 'var(--brandFg1)',
    opacity: 0.55,
    fill: 'none',
    strokeLinecap: 'round',
  },
  computingPath: {
    strokeDasharray: '6 3',
    animationName: {
      '0%': { strokeDashoffset: 0 },
      to: { strokeDashoffset: -9 },
    },
    animationDuration: '0.8s',
    animationTimingFunction: 'linear',
    animationIterationCount: 'infinite',
  },
});

function DagEdgeInner(props: EdgeProps) {
  const styles = useStyles();
  const { sourceX, sourceY, targetX, targetY, sourcePosition, targetPosition, selected } = props;
  const [edgePath] = getBezierPath({ sourceX, sourceY, sourcePosition, targetX, targetY, targetPosition });

  // Check if computing from edge data
  const computing = (props.data?.computing as boolean | undefined) ?? false;

  return (
    <BaseEdge
      path={edgePath}
      className={`${styles.edgePath} ${computing ? styles.computingPath : ''}`}
      style={selected ? { opacity: 1 } : undefined}
    />
  );
}

export const DagEdgeComponent = memo(DagEdgeInner);

// Backward-compatible re-export for existing consumers
export { DagEdgeComponent as DagEdge };
