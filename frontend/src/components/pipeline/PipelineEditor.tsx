import { useCallback, useRef, useState, useEffect } from 'react';
import {
  ReactFlow,
  Background,
  Controls,
  MiniMap,
  useNodesState,
  useEdgesState,
  type Connection,
  type Node,
  type Edge,
  type ReactFlowInstance,
} from '@xyflow/react';
import '@xyflow/react/dist/style.css';
import { makeStyles, mergeClasses, shorthands } from '@fluentui/react-components';
import { usePipelineStore } from '../../stores/usePipelineStore';
import { DagNode, type DagNodeData } from './DagNode';
import { DagEdge } from './DagEdge';
import { useToastStore } from '../../stores/useToastStore';
import { PipelineToolbar } from './PipelineToolbar';
import type { PluginDragData } from '../plugin-browser/PluginCard';

const nodeTypes = { dagNode: DagNode };
const edgeTypes = { dagEdge: DagEdge };

const useStyles = makeStyles({
  container: {
    flex: 1,
    display: 'flex',
    flexDirection: 'column',
    minHeight: 0,
    background: 'var(--neutralBg1)',
  },
  canvas: {
    flex: 1,
    position: 'relative',
  },
  dropHint: {
    position: 'absolute',
    inset: '8px',
    border: '2px dashed transparent',
    borderRadius: '8px',
    display: 'flex',
    alignItems: 'center',
    justifyContent: 'center',
    color: '#505050',
    fontSize: '12px',
    pointerEvents: 'none',
    transition: 'border-color 200ms, background 200ms',
    zIndex: 5,
  },
  dragOver: {
    ...shorthands.borderColor('#479ef5'),
    background: 'rgba(71,158,245,0.03)',
  },
});

export function PipelineEditor() {
  const styles = useStyles();
  const reactFlowWrapper = useRef<HTMLDivElement>(null);
  const [reactFlowInstance, setReactFlowInstance] = useState<ReactFlowInstance | null>(null);
  const [isDragOver, setIsDragOver] = useState(false);
  const isDraggingRef = useRef(false);

  const storeNodes = usePipelineStore((s) => s.nodes);
  const storeEdges = usePipelineStore((s) => s.edges);
  const addOpNode = usePipelineStore((s) => s.addOpNode);
  const connectNodes = usePipelineStore((s) => s.connectNodes);
  const selectNode = usePipelineStore((s) => s.selectNode);
  const moveNode = usePipelineStore((s) => s.moveNode);

  // Convert store nodes to ReactFlow format
  const [nodes, setNodes, onNodesChange] = useNodesState(
    storeNodes.map((n) => ({
      id: n.id,
      type: 'dagNode',
      position: n.position,
      data: {
        ...n.data,
        op_id: n.op_id ?? n.data.opId,
        label: n.label ?? n.data.label,
        enabled: n.enabled ?? n.data.enabled,
        params: n.params ?? n.data.params,
        state: n.state,
      } as unknown as DagNodeData,
    })) as Node[],
  );
  const [edges, setEdges, onEdgesChange] = useEdgesState(
    storeEdges.map((e) => ({
      id: e.id,
      source: e.source,
      target: e.target,
      sourceHandle: e.sourceHandle ?? null,
      targetHandle: e.targetHandle ?? null,
      type: 'dagEdge',
      data: e as unknown as Record<string, unknown>,
    })) as Edge[],
  );

  // Sync store -> ReactFlow when store changes externally
  useEffect(() => {
    if (isDraggingRef.current) return;
    setNodes(
      storeNodes.map((n) => ({
        id: n.id,
        type: 'dagNode',
        position: n.position,
        data: {
          ...n.data,
          op_id: n.op_id ?? n.data.opId,
          label: n.label ?? n.data.label,
          enabled: n.enabled ?? n.data.enabled,
          params: n.params ?? n.data.params,
          state: n.state,
        } as unknown as DagNodeData,
      })) as Node[],
    );
    setEdges(
      storeEdges.map((e) => ({
        id: e.id,
        source: e.source,
        target: e.target,
        sourceHandle: e.sourceHandle ?? null,
        targetHandle: e.targetHandle ?? null,
        type: 'dagEdge',
        data: e as unknown as Record<string, unknown>,
      })) as Edge[],
    );
  }, [storeNodes, storeEdges, setNodes, setEdges]);

  // Listen for zoom events from PipelineToolbar
  useEffect(() => {
    if (!reactFlowInstance) return;
    const onZoomIn = () => reactFlowInstance.zoomIn();
    const onZoomOut = () => reactFlowInstance.zoomOut();
    const onFit = () => reactFlowInstance.fitView();
    window.addEventListener('imgcore:zoom-in', onZoomIn);
    window.addEventListener('imgcore:zoom-out', onZoomOut);
    window.addEventListener('imgcore:fit-to-window', onFit);
    return () => {
      window.removeEventListener('imgcore:zoom-in', onZoomIn);
      window.removeEventListener('imgcore:zoom-out', onZoomOut);
      window.removeEventListener('imgcore:fit-to-window', onFit);
    };
  }, [reactFlowInstance]);

  // Wrap onNodesChange to sync structural changes (remove) back to store
  const handleNodesChange: typeof onNodesChange = useCallback(
    (changes) => {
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
  const handleEdgesChange: typeof onEdgesChange = useCallback(
    (changes) => {
      onEdgesChange(changes);
      for (const change of changes) {
        if (change.type === 'remove') {
          const state = usePipelineStore.getState();
          state.setEdges(state.edges.filter((e) => e.id !== change.id));
        }
      }
    },
    [onEdgesChange],
  );

  const onConnect = useCallback(
    (connection: Connection) => {
      if (!connection.source || !connection.target) return;
      connectNodes(
        connection.source,
        connection.sourceHandle ?? 'output',
        connection.target,
        connection.targetHandle ?? 'input',
      );
    },
    [connectNodes],
  );

  const onNodeClick = useCallback(
    (_: React.MouseEvent, node: Node) => {
      selectNode(node.id);
    },
    [selectNode],
  );

  const onNodeDragStart = useCallback(
    () => {
      isDraggingRef.current = true;
    },
    [],
  );

  const onNodeDragStop = useCallback(
    (_: MouseEvent | TouchEvent, node: Node) => {
      isDraggingRef.current = false;
      moveNode(node.id, { x: node.position.x, y: node.position.y });
    },
    [moveNode],
  );

  const onDrop = useCallback(
    async (event: React.DragEvent<HTMLDivElement>) => {
      event.preventDefault();
      setIsDragOver(false);
      const raw = event.dataTransfer.getData('application/plugin');
      if (!raw || !reactFlowInstance) return;

      try {
        const pluginData: PluginDragData = JSON.parse(raw);
        const position = reactFlowInstance.screenToFlowPosition({
          x: event.clientX,
          y: event.clientY,
        });
        // Use V2 API-backed addOpNode
        await addOpNode(pluginData.opId, { x: position.x, y: position.y });
      } catch (err) {
        console.warn('Drop failed:', err);
        useToastStore.getState().showToast({ type: 'error', title: 'Failed to drop plugin', message: String(err) });
      }
    },
    [reactFlowInstance, addOpNode],
  );

  const onDragOver = useCallback(
    (event: React.DragEvent<HTMLDivElement>) => {
      event.preventDefault();
      event.dataTransfer.dropEffect = 'copy';
      setIsDragOver(true);
    },
    [],
  );

  const onDragLeave = useCallback(() => {
    setIsDragOver(false);
  }, []);

  return (
    <div className={styles.container} data-testid="dag-editor">
      <PipelineToolbar />
      <div ref={reactFlowWrapper} className={styles.canvas} onDragLeave={onDragLeave}>
        <div className={mergeClasses(styles.dropHint, isDragOver && styles.dragOver)}>
          {isDragOver ? 'Drop a plugin here' : ''}
        </div>
        <ReactFlow
          nodes={nodes}
          edges={edges}
          onNodesChange={handleNodesChange}
          onEdgesChange={handleEdgesChange}
          onConnect={onConnect}
          onInit={(instance) => setReactFlowInstance(instance)}
          onDrop={onDrop}
          onDragOver={onDragOver}
          onNodeClick={onNodeClick}
          onNodeDragStart={onNodeDragStart}
          onNodeDragStop={onNodeDragStop}
          nodeTypes={nodeTypes}
          edgeTypes={edgeTypes}
          fitView
          minZoom={0.1}
          maxZoom={4}
          defaultEdgeOptions={{ type: 'dagEdge' }}
          deleteKeyCode="Delete"
          multiSelectionKeyCode="Control"
        >
          <Background color="rgba(255,255,255,0.015)" gap={32} />
          <Controls showInteractive={false} />
          <MiniMap
            style={{ width: 130, height: 80, bottom: 12, right: 12 }}
            nodeColor="#333"
            maskColor="rgba(0,0,0,0.5)"
            pannable
            zoomable
          />
        </ReactFlow>
      </div>
    </div>
  );
}
