import { memo } from 'react';
import { BaseEdge, getBezierPath, type EdgeProps } from '@xyflow/react';
import { makeStyles } from '@fluentui/react-components';

const useStyles = makeStyles({
  edgePath: {
    strokeWidth: 2.5,
    stroke: '#479ef5',
    opacity: 0.55,
    fill: 'none',
    strokeLinecap: 'round',
  },
  computingPath: {
    strokeDasharray: '6 3',
    animationName: {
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
// eslint-disable-next-line react-refresh/only-export-components
export { DagEdgeComponent as DagEdge };
