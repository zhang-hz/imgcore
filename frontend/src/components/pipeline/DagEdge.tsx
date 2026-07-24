import type { FunctionComponent } from 'react';
import { BaseEdge, getBezierPath, type EdgeProps, type Edge } from '@xyflow/react';

export type DagEdgeData = Record<string, never>;

export const DagEdge: FunctionComponent<EdgeProps<Edge<DagEdgeData>>> = ({
  id,
  sourceX,
  sourceY,
  targetX,
  targetY,
  sourcePosition,
  targetPosition,
  selected,
}) => {
  const [edgePath] = getBezierPath({
    sourceX,
    sourceY,
    sourcePosition,
    targetX,
    targetY,
    targetPosition,
  });

  return (
    <BaseEdge
      id={id}
      path={edgePath}
      style={{
        stroke: selected ? 'var(--color-accent)' : 'var(--color-border-hover)',
        strokeWidth: selected ? 3 : 2,
      }}
    />
  );
};
