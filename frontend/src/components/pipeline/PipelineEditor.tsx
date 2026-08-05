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
import { useSettingsStore } from '../../stores/useSettingsStore';
import type { PipelineNode, PipelineEdge } from '../../types/pipeline';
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
  // F07：网格/吸附设置消费（settings 持久化后真正生效）
  const pipelineState = usePipelineStore((s) => s.pipelineState);
  const showGrid = useSettingsStore((s) => s.settings.showGrid);
  const gridSize = useSettingsStore((s) => s.settings.gridSize);
  const snapToGrid = useSettingsStore((s) => s.settings.snapToGrid);

  // Convert store nodes to ReactFlow format
  // 注意：后端 PersistedNode 无 data 字段（op_id/label/enabled/params 为顶层），
  // 旧代码 `n.label ?? n.data.label` 在 label 为 null 时解引用 undefined.data 抛
  // TypeError（打包应用实测：添加节点后 Develop 视图整体被 ErrorBoundary 兜底）——
  // 统一改可选链（data 可能不存在，标签等以顶层字段为准）。
  const toFlowNode = (n: PipelineNode): Node => ({
    id: n.id,
    type: 'dagNode',
    position: n.position,
    data: {
      ...n.data,
      op_id: n.op_id ?? n.data?.opId,
      label: n.label ?? n.data?.label,
      enabled: n.enabled ?? n.data?.enabled,
      params: n.params ?? n.data?.params,
      state: n.state,
    } as unknown as DagNodeData,
  });

  // F31：DagEdge 计算状态数据源——执行期间（pipelineState=computing）给所有
  // 边标 computing（粗粒度：不做逐节点精细状态，执行结束自动复位）
  const toFlowEdge = useCallback(
    (e: PipelineEdge, computing: boolean): Edge => ({
      id: e.id,
      source: e.source,
      target: e.target,
      sourceHandle: e.sourceHandle ?? null,
      targetHandle: e.targetHandle ?? null,
      type: 'dagEdge',
      data: { ...e, computing } as unknown as Record<string, unknown>,
    }),
    [],
  );

  const [nodes, setNodes, onNodesChange] = useNodesState(storeNodes.map(toFlowNode) as Node[]);
  const [edges, setEdges, onEdgesChange] = useEdgesState(
    storeEdges.map((e) => toFlowEdge(e, pipelineState === 'computing')),
  );

  // Sync store -> ReactFlow when store changes externally。
  // F03：toFlowNode 重建节点会丢 ReactFlow 本地 selected 标志（选中高亮消失）——
  // 同步时从上一帧节点合并 selected，保证选中态跨 store 更新保持
  useEffect(() => {
    if (isDraggingRef.current) return;
    setNodes(
      (prev) =>
        storeNodes.map((n) => {
          const flowNode = toFlowNode(n) as Node;
          const prevNode = prev.find((p) => p.id === n.id);
          if (prevNode?.selected) flowNode.selected = true;
          return flowNode;
        }) as Node[],
    );
  }, [storeNodes, setNodes]);

  // 边同步：执行状态（computing）变化时刷新流动动画标记
  useEffect(() => {
    if (isDraggingRef.current) return;
    setEdges(
      (prev) =>
        storeEdges.map((e) => {
          const edge = toFlowEdge(e, pipelineState === 'computing');
          const prevEdge = prev.find((p) => p.id === e.id);
          if (prevEdge?.selected) edge.selected = true;
          return edge;
        }),
    );
  }, [storeEdges, pipelineState, setEdges, toFlowEdge]);

  // F07：Ctrl+A（Develop 模式）全选节点——App 派发事件，编辑器内全选
  useEffect(() => {
    const onSelectAll = () => {
      setNodes((prev) => prev.map((n) => ({ ...n, selected: true })));
    };
    window.addEventListener('imgcore:select-all-nodes', onSelectAll);
    return () => window.removeEventListener('imgcore:select-all-nodes', onSelectAll);
  }, [setNodes]);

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
          usePipelineStore.getState().disconnectNodes(change.id);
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
          // F07：snapToGrid 设置生效（拖拽吸附网格）
          snapToGrid={snapToGrid}
          snapGrid={[gridSize, gridSize]}
        >
          {showGrid && (
            <Background color="rgba(255,255,255,0.015)" gap={gridSize} />
          )}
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
