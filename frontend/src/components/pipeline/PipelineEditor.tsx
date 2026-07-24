import { makeStyles } from '@fluentui/react-components';
import type { FunctionComponent } from 'react';
import { useCallback, useRef, useEffect } from 'react';
import {
  ReactFlow,
  ReactFlowProvider,
  Background,
  Controls,
  MiniMap,
  BackgroundVariant,
  useNodesState,
  useEdgesState,
  addEdge,
  SelectionMode,
  type Connection,
  type Node,
  type Edge,
  type NodeChange,
  type EdgeChange,
} from '@xyflow/react';
import '@xyflow/react/dist/style.css';
import { DagNode, type DagNodeData } from './DagNode';
import { DagEdge } from './DagEdge';
import { PipelineToolbar } from './PipelineToolbar';
import { usePipelineStore } from '../../stores/usePipelineStore';

const useStyles = makeStyles({
  root: {
    width: '100%',
    height: '100%',
    minHeight: 0,
    display: 'flex',
    flexDirection: 'column',
  },
  canvas: {
    flex: 1,
    minHeight: 0,
  },
});

const nodeTypes = {
  operator: DagNode,
};

const edgeTypes = {
  default: DagEdge,
};

const defaultEdgeOptions = {
  type: 'default' as const,
  animated: false,
  style: { stroke: 'var(--color-border-hover)', strokeWidth: 2 },
};

/** Convert a store PipelineNode into a React Flow Node. */
function toRfNode(n: {
  id: string;
  type: string;
  position: { x: number; y: number };
  data: DagNodeData;
}): Node<DagNodeData> {
  return {
    id: n.id,
    type: n.type as 'operator',
    position: n.position,
    data: n.data,
  };
}

/** Convert a store PipelineEdge into a React Flow Edge. */
function toRfEdge(e: {
  id: string;
  source: string;
  target: string;
  sourceHandle?: string;
  targetHandle?: string;
  type?: string;
  animated?: boolean;
}): Edge {
  return {
    id: e.id,
    source: e.source,
    target: e.target,
    sourceHandle: e.sourceHandle ?? undefined,
    targetHandle: e.targetHandle ?? undefined,
    type: (e.type ?? 'default') as 'default',
    animated: e.animated,
  };
}

export const PipelineEditor: FunctionComponent = () => {
  const styles = useStyles();
  const reactFlowWrapper = useRef<HTMLDivElement>(null);

  const storeNodes = usePipelineStore((s) => s.nodes);
  const storeEdges = usePipelineStore((s) => s.edges);
  const setEdges = usePipelineStore((s) => s.setEdges);
  const setSelectedNode = usePipelineStore((s) => s.setSelectedNode);

  // Initialize React Flow state from store
  const [nodes, setNodesState, onNodesChange] = useNodesState<Node<DagNodeData>>(
    storeNodes.map((n) =>
      toRfNode(n as unknown as { id: string; type: string; position: { x: number; y: number }; data: DagNodeData }),
    ),
  );
  const [edges, setEdgesState, onEdgesChange] = useEdgesState<Edge>(
    storeEdges.map((e) => toRfEdge(e)),
  );

  // Sync store -> ReactFlow when store changes externally
  const prevStoreVersion = useRef('');

  useEffect(() => {
    const storeVersion = JSON.stringify(storeNodes) + JSON.stringify(storeEdges);
    if (storeVersion !== prevStoreVersion.current) {
      prevStoreVersion.current = storeVersion;
      setNodesState(
        storeNodes.map((n) =>
          toRfNode(n as unknown as { id: string; type: string; position: { x: number; y: number }; data: DagNodeData }),
        ),
      );
      setEdgesState(storeEdges.map((e) => toRfEdge(e)));
    }
  }, [storeNodes, storeEdges, setNodesState, setEdgesState]);

  // Wrap onNodesChange to sync structural changes (remove) back to store
  const handleNodesChange = useCallback(
    (changes: NodeChange<Node<DagNodeData>>[]) => {
      onNodesChange(changes);
      for (const change of changes) {
        if (change.type === 'remove') {
          usePipelineStore.getState().removeNode(change.id);
        }
      }
    },
    [onNodesChange],
  );

  // Wrap onEdgesChange to sync edge removals back to store
  const handleEdgesChange = useCallback(
    (changes: EdgeChange<Edge>[]) => {
      onEdgesChange(changes);
      const removed: string[] = [];
      for (const change of changes) {
        if (change.type === 'remove') {
          removed.push(change.id);
        }
      }
      if (removed.length > 0) {
        const currentEdges = usePipelineStore.getState().edges;
        usePipelineStore.getState().setEdges(currentEdges.filter((e) => !removed.includes(e.id)));
      }
    },
    [onEdgesChange],
  );

  const onConnect = useCallback(
    (connection: Connection) => {
      const edgeId = `edge_${Date.now()}`;
      const rfEdge: Edge = {
        id: edgeId,
        source: connection.source,
        target: connection.target,
        sourceHandle: connection.sourceHandle ?? undefined,
        targetHandle: connection.targetHandle ?? undefined,
        type: 'default',
      };
      setEdgesState((eds) => addEdge(rfEdge, eds));
      setEdges([...storeEdges, { id: edgeId, source: connection.source, target: connection.target }]);
    },
    [setEdges, setEdgesState, storeEdges],
  );

  const onNodeClick = useCallback(
    (_event: React.MouseEvent, node: Node) => {
      setSelectedNode(node.id);
    },
    [setSelectedNode],
  );

  const onPaneClick = useCallback(() => {
    setSelectedNode(null);
  }, [setSelectedNode]);

  const onDragOver = useCallback((event: React.DragEvent<HTMLDivElement>) => {
    event.preventDefault();
    event.dataTransfer.dropEffect = 'copy';
  }, []);

  const onDrop = useCallback((event: React.DragEvent<HTMLDivElement>) => {
    event.preventDefault();
    const dataStr = event.dataTransfer.getData('application/json');
    if (!dataStr) return;

    const reactFlowBounds = reactFlowWrapper.current?.getBoundingClientRect();
    if (!reactFlowBounds) return;

    try {
      const operator = JSON.parse(dataStr) as { op_id: string; name: string };
      const position = {
        x: event.clientX - reactFlowBounds.left - 75,
        y: event.clientY - reactFlowBounds.top - 20,
      };

      usePipelineStore.getState().addNode({
        id: '',
        opId: operator.op_id,
        x: position.x,
        y: position.y,
        params: {},
        enabled: true,
        label: operator.name,
      });
    } catch (e) {
      console.error('Failed to parse dropped plugin data', e);
    }
  }, []);

  return (
    <ReactFlowProvider>
      <div className={styles.root}>
        <PipelineToolbar />
        <div ref={reactFlowWrapper} className={styles.canvas}>
          <ReactFlow
            nodes={nodes}
            edges={edges}
            onNodesChange={handleNodesChange}
            onEdgesChange={handleEdgesChange}
            onConnect={onConnect}
            onNodeClick={onNodeClick}
            onPaneClick={onPaneClick}
            onDragOver={onDragOver}
            onDrop={onDrop}
            nodeTypes={nodeTypes}
            edgeTypes={edgeTypes}
            defaultEdgeOptions={defaultEdgeOptions}
            selectionMode={SelectionMode.Partial}
            fitView
            minZoom={0.1}
            maxZoom={4}
            deleteKeyCode="Delete"
            multiSelectionKeyCode="Shift"
            snapToGrid
            snapGrid={[20, 20]}
          >
            <Background
              variant={BackgroundVariant.Dots}
              gap={20}
              size={1}
              color="var(--color-canvas-dot)"
            />
            <Controls
              showInteractive={false}
              className="react-flow__controls"
            />
            <MiniMap
              nodeStrokeWidth={3}
              pannable
              zoomable
              style={{
                width: 150,
                height: 80,
                backgroundColor: 'var(--color-bg-primary)',
              }}
              nodeColor="var(--color-bg-tertiary)"
              maskColor="rgba(0,0,0,0.3)"
            />
          </ReactFlow>
        </div>
      </div>
    </ReactFlowProvider>
  );
};
