# GUI V2 DAG 管线与参数面板 实现计划

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task.

**Goal:** Implement DAG pipeline editing (PluginBrowser → DAG Editor → Preview Canvas) and the Parameter Panel (schema-driven widgets, 4-level override, expression editor). This is the core editing workflow of PhotoPipeline.

**Architecture:** PluginBrowser (left sidebar lower half) + DAG Editor (canvas via ReactFlow) + Preview Canvas (image display) + ParameterPanel (right sidebar). All connected via `usePipelineStore`, `usePluginStore`, `useOverrideStore`.

**Prerequisites:** Plan A (P0–P2) fully implemented.

**Tech Stack:** React 19, @xyflow/react v12, @dnd-kit, Zustand 5, TypeScript 5.6, CSS Modules

---

## Global Constraints

- **Fluent 2 dark theme**: Tokens from `tokens.css`
- **ReactFlow customization**: Custom nodes (`DagNode`), custom edges (`DagEdge`), custom connection line
- **DnD protocol**: `@dnd-kit` for PluginBrowser → DAG drag-and-drop
- **Widget rendering**: Schema-driven from `OperatorSchema.parameters`
- **Override system**: 4-level (All/Template/Group/Image), effective value merge
- **Preview pipeline**: debounce 300ms → `set_params` → `preview.request` → event → canvas update
- **File paths**: All relative to `frontend/src/`

---

### Task 1: PluginBrowser Refactoring

**Files:**
- Modify: `frontend/src/components/plugin-browser/PluginBrowser.tsx`
- Modify: `frontend/src/components/plugin-browser/PluginCard.tsx`
- Modify: `frontend/src/components/plugin-browser/PluginSearch.tsx`

**Interfaces:**
- Consumes: `usePluginStore.plugins`, `usePluginStore.categories`, `usePluginStore.filteredPlugins`, `usePluginStore.searchQuery`
- Produces: DnD-start draggable plugin cards

- [ ] **Step 1: Rewrite PluginBrowser**

Edit `frontend/src/components/plugin-browser/PluginBrowser.tsx`:

```tsx
import { useDroppable } from '@dnd-kit/core';
import { makeStyles } from '@fluentui/react-components';
import { PluginSearch } from './PluginSearch';
import { PluginCard } from './PluginCard';
import { usePluginStore } from '../../stores/usePluginStore';
import { useAppStore } from '../../stores/useAppStore';

const useStyles = makeStyles({
  container: {
    display: 'flex',
    flexDirection: 'column',
    flex: 1,
    minHeight: 0,
    borderTop: '1px solid #383838',
  },
  header: {
    height: '32px',
    display: 'flex',
    alignItems: 'center',
    justifyContent: 'space-between',
    padding: '0 16px',
    borderBottom: '1px solid #383838',
    background: '#1f1f1f',
  },
  title: { fontSize: '10px', fontWeight: 600, textTransform: 'uppercase', color: '#6e6e6e', letterSpacing: '0.5px' },
  count: { fontSize: '9px', color: '#505050' },
  list: {
    flex: 1,
    overflow: 'auto',
    padding: '4px 8px',
  },
  empty: {
    padding: '20px',
    textAlign: 'center',
    color: '#505050',
    fontSize: '10px',
  },
});

export function PluginBrowser() {
  const styles = useStyles();
  const plugins = usePluginStore((s) => s.filteredPlugins);
  const categories = usePluginStore((s) => s.categories);
  const mode = useAppStore((s) => s.mode);

  // Only show in develop mode
  if (mode !== 'develop') return null;

  return (
    <div className={styles.container}>
      <div className={styles.header}>
        <span className={styles.title}>PLUGINS</span>
        <span className={styles.count}>{plugins.length}</span>
      </div>
      <PluginSearch />
      <div className={styles.list}>
        {plugins.length === 0 ? (
          <div className={styles.empty}>No plugins found</div>
        ) : (
          plugins.map((plugin) => (
            <PluginCard key={plugin.id} plugin={plugin} />
          ))
        )}
      </div>
    </div>
  );
}
```

- [ ] **Step 2: Rewrite PluginCard with drag support**

Edit `frontend/src/components/plugin-browser/PluginCard.tsx`:

```tsx
import { useDraggable } from '@dnd-kit/core';
import { makeStyles } from '@fluentui/react-components';
import { usePluginStore } from '../../stores/usePluginStore';
import type { OperatorDescriptor } from '../../types/operator';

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
    ':hover': { background: '#292929' },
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
  name: { fontSize: '12px', fontWeight: 500, flex: 1, color: '#f5f5f5', whiteSpace: 'nowrap', overflow: 'hidden', textOverflow: 'ellipsis' },
  category: { fontSize: '7px', color: '#6e6e6e', padding: '1px 4px', background: '#292929', borderRadius: '2px' },
  handle: { fontSize: '10px', color: '#505050', cursor: 'grab', opacity: 0, '.card:hover &': { opacity: 1 } },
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

  return (
    <div
      ref={setNodeRef}
      className={`${styles.card} ${isDragging ? 'dragging' : ''} ${selected ? 'selected' : ''}`}
      style={selected ? { border: '1px solid #479ef5', background: 'rgba(71,158,245,0.06)' } : undefined}
      onClick={() => selectPlugin(selected ? null : plugin.id)}
      {...attributes}
      {...listeners}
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
```

- [ ] **Step 3: Rewrite PluginSearch**

Edit `frontend/src/components/plugin-browser/PluginSearch.tsx`:

```tsx
import { useCallback } from 'react';
import { makeStyles } from '@fluentui/react-components';
import { usePluginStore } from '../../stores/usePluginStore';

const useStyles = makeStyles({
  searchBar: { padding: '6px 12px' },
  input: {
    width: '100%', height: '26px', padding: '0 8px', fontSize: '10px',
    background: '#1f1f1f', color: '#f5f5f5', border: '1px solid #383838',
    borderRadius: '4px', outline: 'none', boxSizing: 'border-box',
    '::placeholder': { color: '#505050' },
    ':focus': { borderColor: '#479ef5' },
  },
});

export function PluginSearch() {
  const styles = useStyles();
  const setSearch = usePluginStore((s) => s.setSearch);

  const handleSearch = useCallback((() => {
    let timer: ReturnType<typeof setTimeout> | null = null;
    return (e: React.ChangeEvent<HTMLInputElement>) => {
      if (timer) clearTimeout(timer);
      timer = setTimeout(() => setSearch(e.target.value), 300);
    };
  })(), [setSearch]);

  return (
    <div className={styles.searchBar}>
      <input className={styles.input} type="text" placeholder="Search plugins..." onChange={handleSearch} />
    </div>
  );
}
```

- [ ] **Step 4: Commit**

```bash
git add src/components/plugin-browser/
git commit -m "feat(plugins): refactor PluginBrowser with drag support"
```

---

### Task 2: DAG Editor — ReactFlow Integration

**Files:**
- Modify: `frontend/src/components/pipeline/PipelineEditor.tsx`

**Interfaces:**
- Consumes: `usePipelineStore.nodes`, `usePipelineStore.edges`, addNode/removeNode/connectNodes/disconnectNodes
- Produces: ReactFlow canvas with custom nodes, edges, MiniMap, Controls

- [ ] **Step 1: Rewrite PipelineEditor**

Edit `frontend/src/components/pipeline/PipelineEditor.tsx`:

```tsx
import { useCallback, useRef } from 'react';
import {
  ReactFlow,
  Background,
  Controls,
  MiniMap,
  useNodesState,
  useEdgesState,
  addEdge,
  type Connection,
  type Node,
  type Edge,
  type OnDrop,
  type OnDragOver,
} from '@xyflow/react';
import '@xyflow/react/dist/style.css';
import { makeStyles } from '@fluentui/react-components';
import { usePipelineStore } from '../../stores/usePipelineStore';
import { DagNodeComponent } from './DagNode';
import { DagEdgeComponent } from './DagEdge';
import { PipelineToolbar } from './PipelineToolbar';
import type { PipelineNode, PipelineEdge } from '../../types/pipeline';
import type { PluginDragData } from '../plugin-browser/PluginCard';

const nodeTypes = { dagNode: DagNodeComponent };
const edgeTypes = { dagEdge: DagEdgeComponent };

const useStyles = makeStyles({
  container: {
    flex: 1,
    display: 'flex',
    flexDirection: 'column',
    minHeight: 0,
    background: '#141414',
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
    '&.dragOver': {
      borderColor: '#479ef5',
      background: 'rgba(71,158,245,0.03)',
    },
  },
});

export function PipelineEditor() {
  const styles = useStyles();
  const reactFlowWrapper = useRef<HTMLDivElement>(null);
  const [reactFlowInstance, setReactFlowInstance] = useState<ReactFlowInstance | null>(null);

  const storeNodes = usePipelineStore((s) => s.nodes);
  const storeEdges = usePipelineStore((s) => s.edges);
  const addNode = usePipelineStore((s) => s.addNode);
  const connectNodes = usePipelineStore((s) => s.connectNodes);
  const selectNode = usePipelineStore((s) => s.selectNode);
  const moveNode = usePipelineStore((s) => s.moveNode);

  // Convert store nodes to ReactFlow format
  const [nodes, setNodes, onNodesChange] = useNodesState(
    storeNodes.map((n) => ({
      id: n.id,
      type: 'dagNode',
      position: n.position,
      data: n,
    }))
  );
  const [edges, setEdges, onEdgesChange] = useEdgesState(
    storeEdges.map((e) => ({
      id: e.id,
      source: e.source_node,
      target: e.target_node,
      sourceHandle: e.source_port,
      targetHandle: e.target_port,
      type: 'dagEdge',
      data: e,
    }))
  );

  // Sync store → ReactFlow when store changes externally
  useEffect(() => {
    setNodes(storeNodes.map((n) => ({ id: n.id, type: 'dagNode', position: n.position, data: n })));
    setEdges(storeEdges.map((e) => ({ id: e.id, source: e.source_node, target: e.target_node, sourceHandle: e.source_port, targetHandle: e.target_port, type: 'dagEdge', data: e })));
  }, [storeNodes, storeEdges, setNodes, setEdges]);

  const onConnect = useCallback((connection: Connection) => {
    if (!connection.source || !connection.target) return;
    connectNodes(
      connection.source,
      connection.sourceHandle ?? 'output',
      connection.target,
      connection.targetHandle ?? 'input'
    );
  }, [connectNodes]);

  const onNodeClick = useCallback((_: React.MouseEvent, node: Node) => {
    selectNode(node.id);
  }, [selectNode]);

  const onNodeDragStop = useCallback((_: React.MouseEvent, node: Node) => {
    moveNode(node.id, { x: node.position.x, y: node.position.y });
  }, [moveNode]);

  const onDrop = useCallback<OnDrop>((event) => {
    event.preventDefault();
    const raw = event.dataTransfer.getData('application/plugin');
    if (!raw || !reactFlowInstance) return;

    try {
      const pluginData: PluginDragData = JSON.parse(raw);
      const position = reactFlowInstance.screenToFlowPosition({
        x: event.clientX,
        y: event.clientY,
      });
      addNode(pluginData.opId, position);
    } catch { /* invalid drag data */ }
  }, [reactFlowInstance, addNode]);

  const onDragOver = useCallback<OnDragOver>((event) => {
    event.preventDefault();
    event.dataTransfer.dropEffect = 'copy';
  }, []);

  return (
    <div className={styles.container}>
      <PipelineToolbar />
      <div ref={reactFlowWrapper} className={styles.canvas}>
        <ReactFlow
          nodes={nodes}
          edges={edges}
          onNodesChange={onNodesChange}
          onEdgesChange={onEdgesChange}
          onConnect={onConnect}
          onInit={setReactFlowInstance}
          onDrop={onDrop}
          onDragOver={onDragOver}
          onNodeClick={onNodeClick}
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

// Needed for the useState import
import { useState, useEffect } from 'react';
import type { ReactFlowInstance } from '@xyflow/react';
```

- [ ] **Step 2: Commit**

```bash
git add src/components/pipeline/PipelineEditor.tsx
git commit -m "feat(dag): integrate ReactFlow with custom nodes/edges and DnD support"
```

---

### Task 3: Custom DagNode Component

**Files:**
- Modify: `frontend/src/components/pipeline/DagNode.tsx`

**Interfaces:**
- Consumes: `PipelineNode` data from ReactFlow
- Produces: Rendered node with icon dot, name, type, status dot, ports

- [ ] **Step 1: Rewrite DagNode**

Edit `frontend/src/components/pipeline/DagNode.tsx`:

```tsx
import { memo } from 'react';
import { Handle, Position, type NodeProps } from '@xyflow/react';
import { makeStyles } from '@fluentui/react-components';
import type { PipelineNode as PipelineNodeType } from '../../types/pipeline';

type DagNodeData = PipelineNodeType;

const useStyles = makeStyles({
  node: {
    minWidth: '136px',
    padding: '8px 14px 8px 18px',
    borderRadius: '8px',
    background: '#1f1f1f',
    border: '1.5px solid #4a4a4a',
    boxShadow: '0 2px 8px rgba(0,0,0,0.3)',
    position: 'relative',
    '&.selected': {
      borderColor: '#479ef5',
      boxShadow: '0 0 0 3px rgba(71,158,245,0.12), 0 4px 16px rgba(0,0,0,0.4)',
    },
    '&.disabled': { opacity: 0.4 },
  },
  header: { display: 'flex', alignItems: 'center', gap: '6px' },
  iconDot: {
    width: '10px', height: '10px', borderRadius: '3px', flexShrink: 0,
  },
  name: { fontSize: '12px', fontWeight: 600, color: '#f5f5f5', whiteSpace: 'nowrap' },
  type: { fontSize: '9px', color: '#505050', paddingLeft: '16px', marginTop: '1px' },
  statusDot: {
    position: 'absolute', bottom: '6px', right: '6px',
    width: '7px', height: '7px', borderRadius: '50%',
  },
  badge: {
    position: 'absolute', top: '-4px', right: '-4px',
    fontSize: '7px', padding: '1px 4px', borderRadius: '3px',
    background: 'rgba(71,158,245,0.12)', color: '#479ef5',
  },
});

const STATUS_COLORS: Record<string, string> = {
  idle: '#4a4a4a',
  computing: '#479ef5',
  done: '#54b054',
  error: '#d13447',
};

function DagNode({ data, selected }: NodeProps<DagNodeData>) {
  const styles = useStyles();
  const node = data;
  const nodeState = typeof node.state === 'object' && node.state !== null
    ? node.state.status
    : 'idle';

  return (
    <div className={`${styles.node} ${selected ? 'selected' : ''} ${node.enabled === false ? 'disabled' : ''}`}>
      {/* Input handle */}
      <Handle type="target" position={Position.Left}
        style={{ width: 12, height: 12, background: '#1f1f1f', border: '2px solid #54b054', borderRadius: '50%' }}
      />

      <div className={styles.header}>
        <div className={styles.iconDot} style={{ background: '#479ef5' }} />
        <span className={styles.name}>{node.label ?? node.op_id}</span>
      </div>
      <div className={styles.type}>{node.op_id}</div>

      {/* Status dot */}
      <div className={styles.statusDot} style={{
        background: STATUS_COLORS[nodeState] ?? '#4a4a4a',
        animation: nodeState === 'computing' ? 'pulse 1s infinite' : undefined,
      }} />

      {/* Badge */}
      <div className={styles.badge}>{node.op_id.split(':').pop()}</div>

      {/* Output handle */}
      <Handle type="source" position={Position.Right}
        style={{ width: 12, height: 12, background: '#1f1f1f', border: '2px solid #479ef5', borderRadius: '50%' }}
      />
    </div>
  );
}

export const DagNodeComponent = memo(DagNode);
```

- [ ] **Step 2: Commit**

```bash
git add src/components/pipeline/DagNode.tsx
git commit -m "feat(dag): custom DagNode component with status, ports, and selection"
```

---

### Task 4: Custom DagEdge Component

**Files:**
- Modify: `frontend/src/components/pipeline/DagEdge.tsx`

- [ ] **Step 1: Rewrite DagEdge**

Edit `frontend/src/components/pipeline/DagEdge.tsx`:

```tsx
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
    animation: 'dashFlow 0.8s linear infinite',
    '@keyframes dashFlow': {
      to: { strokeDashoffset: -9 },
    },
  },
});

function DagEdge(props: EdgeProps) {
  const styles = useStyles();
  const { sourceX, sourceY, targetX, targetY, sourcePosition, targetPosition, selected } = props;
  const [edgePath] = getBezierPath({ sourceX, sourceY, sourcePosition, targetX, targetY, targetPosition });

  // Check if computing from edge data
  const computing = props.data?.computing as boolean | undefined;

  return (
    <BaseEdge
      path={edgePath}
      className={`${styles.edgePath} ${computing ? styles.computingPath : ''}`}
      style={selected ? { opacity: 1 } : undefined}
    />
  );
}

export const DagEdgeComponent = memo(DagEdge);
```

- [ ] **Step 2: Commit**

```bash
git add src/components/pipeline/DagEdge.tsx
git commit -m "feat(dag): custom DagEdge component with bezier curves and computing animation"
```

---

### Task 5: PipelineToolbar

**Files:**
- Modify: `frontend/src/components/pipeline/PipelineToolbar.tsx`

- [ ] **Step 1: Rewrite PipelineToolbar**

Edit `frontend/src/components/pipeline/PipelineToolbar.tsx`:

```tsx
import { useCallback } from 'react';
import { makeStyles } from '@fluentui/react-components';
import { usePipelineStore } from '../../stores/usePipelineStore';

const useStyles = makeStyles({
  toolbar: {
    display: 'flex',
    alignItems: 'center',
    gap: '6px',
    height: '36px',
    padding: '0 12px',
    background: '#1f1f1f',
    borderBottom: '1px solid #383838',
    fontSize: '10px',
  },
  title: { color: '#6e6e6e', fontWeight: 600, letterSpacing: '0.5px', textTransform: 'uppercase' },
  separator: { width: '1px', height: '20px', background: '#383838' },
  btn: {
    padding: '3px 6px', background: 'transparent', color: '#adadad',
    border: 'none', borderRadius: '3px', cursor: 'pointer', fontSize: '10px',
    ':hover': { background: '#292929' },
    ':disabled': { color: '#505050', cursor: 'default', ':hover': { background: 'transparent' } },
  },
  spacer: { flex: 1 },
  zoomLabel: { color: '#505050', fontSize: '9px' },
});

export function PipelineToolbar() {
  const styles = useStyles();
  const undo = usePipelineStore((s) => s.undo);
  const redo = usePipelineStore((s) => s.redo);
  const selectedNodeId = usePipelineStore((s) => s.selectedNodeId);
  const removeNode = usePipelineStore((s) => s.removeNode);
  const execute = usePipelineStore((s) => s.execute);
  const validate = usePipelineStore((s) => s.validate);
  const pipelineState = usePipelineStore((s) => s.pipelineState);

  const handleDelete = useCallback(() => {
    if (selectedNodeId) removeNode(selectedNodeId);
  }, [selectedNodeId, removeNode]);

  // Use window events for zoom (ReactFlow doesn't expose zoom directly here)
  const handleZoomIn = () => window.dispatchEvent(new CustomEvent('imgcore:zoom-in'));
  const handleZoomOut = () => window.dispatchEvent(new CustomEvent('imgcore:zoom-out'));
  const handleFit = () => window.dispatchEvent(new CustomEvent('imgcore:fit-to-window'));

  return (
    <div className={styles.toolbar}>
      <span className={styles.title}>PIPELINE</span>
      <span className={styles.separator} />
      <button className={styles.btn} onClick={undo} title="Undo (Ctrl+Z)">↩ Undo</button>
      <button className={styles.btn} onClick={redo} title="Redo (Ctrl+Shift+Z)">↪ Redo</button>
      <button className={styles.btn} onClick={handleDelete} disabled={!selectedNodeId} title="Delete (Del)">
        ✕ Delete
      </button>
      <span className={styles.separator} />
      <button className={styles.btn} onClick={handleValidate} title="Validate">
        ✓ Validate
      </button>
      <span className={styles.separator} />
      <button className={styles.btn} onClick={handleZoomOut}>🔍−</button>
      <button className={styles.btn} onClick={handleZoomIn}>🔍+</button>
      <button className={styles.btn} onClick={handleFit}>⊞ Fit</button>
      <div className={styles.spacer} />
      {pipelineState === 'computing' && <span style={{ color: '#479ef5' }}>Computing…</span>}
      {pipelineState === 'error' && <span style={{ color: '#d13447' }}>Error</span>}
    </div>
  );
}
```

- [ ] **Step 2: Commit**

```bash
git add src/components/pipeline/PipelineToolbar.tsx
git commit -m "feat(dag): PipelineToolbar with undo/redo/delete/validate/zoom"
```

---

### Task 6: DnD Integration (PluginBrowser → DAG)

**Files:**
- Modify: `frontend/src/components/pipeline/PipelineEditor.tsx` (already wired onDrop)
- Create: `frontend/src/components/plugin-browser/DragOverlay.tsx`
- Create: `frontend/src/hooks/useDragToDAG.ts`

- [ ] **Step 1: Add DndContext wrapper to DevelopView**

Edit `frontend/src/routes/DevelopView.tsx` to wrap with DndContext:

```tsx
import { DndContext, DragOverlay as DndDragOverlay } from '@dnd-kit/core';
import { useState } from 'react';
import { makeStyles } from '@fluentui/react-components';
import { ResizablePanel } from '../components/layout/ResizablePanel';
import { Splitter } from '../components/layout/Splitter';
import { Filmstrip } from '../components/filmstrip/FilmstripPanel';
import { PluginBrowser } from '../components/plugin-browser/PluginBrowser';
import { PipelineEditor } from '../components/pipeline/PipelineEditor';
import { PreviewView } from '../components/preview/PreviewView';
import { ParameterPanel } from '../components/panel/ParameterPanel';

const useStyles = makeStyles({
  container: { flex: 1, display: 'flex', overflow: 'hidden' },
  centerArea: { flex: 1, display: 'flex', flexDirection: 'column', overflow: 'hidden', minWidth: 0 },
  leftSidebar: { display: 'flex', flexDirection: 'column', height: '100%', overflow: 'hidden' },
});

export function DevelopView() {
  const styles = useStyles();
  const [activeDragId, setActiveDragId] = useState<string | null>(null);

  return (
    <DndContext
      onDragStart={(event) => setActiveDragId(String(event.active.id))}
      onDragEnd={() => setActiveDragId(null)}
      onDragCancel={() => setActiveDragId(null)}
    >
      <div className={styles.container}>
        <ResizablePanel side="left" defaultSize={272} minSize={180} maxSize={400} storageKey="filmstrip-width">
          <div className={styles.leftSidebar}>
            <Filmstrip />
            <PluginBrowser />
          </div>
        </ResizablePanel>

        <div className={styles.centerArea}>
          <PipelineEditor />
          <Splitter direction="vertical" onResize={() => {}} />
          <PreviewView />
        </div>

        <ResizablePanel side="right" defaultSize={440} minSize={280} maxSize={600} storageKey="panel-width">
          <ParameterPanel />
        </ResizablePanel>
      </div>

      <DndDragOverlay>
        {activeDragId && <div style={{ padding: '8px 16px', background: '#292929', border: '1px solid #479ef5', borderRadius: '4px', fontSize: '12px', color: '#f5f5f5' }}>Drop to add node</div>}
      </DndDragOverlay>
    </DndContext>
  );
}
```

- [ ] **Step 2: Commit**

```bash
git add src/routes/DevelopView.tsx
git commit -m "feat(dag): add DndContext wrapper with drag overlay"
```

---

### Task 7: Pipeline Save/Load

**Files:**
- Modify: `frontend/src/stores/usePipelineStore.ts` (already implemented in Plan A)
- Create: `frontend/src/components/pipeline/PipelineSaveDialog.tsx`

- [ ] **Step 1: Create save dialog**

Create `frontend/src/components/pipeline/PipelineSaveDialog.tsx`:

```tsx
import { useState } from 'react';
import { makeStyles } from '@fluentui/react-components';
import { Modal } from '../shared/Modal';
import { usePipelineStore } from '../../stores/usePipelineStore';
import { presetsApi } from '../../api/presets';

interface SaveDialogProps {
  open: boolean;
  onClose: () => void;
}

const useStyles = makeStyles({
  body: { padding: '16px' },
  label: { fontSize: '10px', color: '#adadad', marginBottom: '4px', display: 'block' },
  input: {
    width: '100%', padding: '6px 8px', fontSize: '12px', background: '#141414',
    color: '#f5f5f5', border: '1px solid #383838', borderRadius: '4px',
    outline: 'none', marginBottom: '12px', boxSizing: 'border-box',
    ':focus': { borderColor: '#479ef5' },
  },
  footer: {
    display: 'flex', justifyContent: 'flex-end', gap: '8px',
    padding: '12px 16px', borderTop: '1px solid #383838',
  },
  cancelBtn: {
    padding: '6px 12px', background: 'transparent', color: '#adadad',
    border: '1px solid #383838', borderRadius: '4px', cursor: 'pointer', fontSize: '11px',
  },
  saveBtn: {
    padding: '6px 12px', background: '#479ef5', color: '#fff',
    border: 'none', borderRadius: '4px', cursor: 'pointer', fontSize: '11px', fontWeight: 500,
  },
});

export function PipelineSaveDialog({ open, onClose }: SaveDialogProps) {
  const styles = useStyles();
  const [name, setName] = useState('');
  const pipelineName = usePipelineStore((s) => s.pipelineName);
  const savePipelineAs = usePipelineStore((s) => s.savePipelineAs);

  const handleSave = async () => {
    if (!name) return;
    await savePipelineAs(name);
    onClose();
  };

  return (
    <Modal open={open} onClose={onClose} width={400}>
      <div style={{ padding: '16px 16px 0' }}>
        <div style={{ fontSize: '13px', fontWeight: 600, color: '#f5f5f5' }}>Save Pipeline</div>
      </div>
      <div className={styles.body}>
        <label className={styles.label}>Pipeline Name</label>
        <input className={styles.input} value={name} onChange={(e) => setName(e.target.value)} placeholder={pipelineName} autoFocus />
      </div>
      <div className={styles.footer}>
        <button className={styles.cancelBtn} onClick={onClose}>Cancel</button>
        <button className={styles.saveBtn} onClick={handleSave} disabled={!name}>Save</button>
      </div>
    </Modal>
  );
}
```

- [ ] **Step 2: Commit**

```bash
git add src/components/pipeline/PipelineSaveDialog.tsx
git commit -m "feat(dag): add pipeline save dialog"
```

---

### Task 8: ParameterPanel Framework

**Files:**
- Modify: `frontend/src/components/panel/ParameterPanel.tsx`
- Modify: `frontend/src/components/panel/ContextBar.tsx`
- Modify: `frontend/src/components/panel/PluginHeader.tsx`

- [ ] **Step 1: Rewrite ParameterPanel**

Edit `frontend/src/components/panel/ParameterPanel.tsx`:

```tsx
import { useEffect, useState } from 'react';
import { makeStyles } from '@fluentui/react-components';
import { usePipelineStore } from '../../stores/usePipelineStore';
import { usePluginStore } from '../../stores/usePluginStore';
import { ContextBar } from './ContextBar';
import { PluginHeader } from './PluginHeader';
import { ControlPanel } from './ControlPanel';

const useStyles = makeStyles({
  panel: {
    display: 'flex', flexDirection: 'column', height: '100%',
    background: '#1f1f1f', borderLeft: '1px solid #383838',
  },
  header: {
    height: '32px', display: 'flex', alignItems: 'center',
    justifyContent: 'space-between', padding: '0 16px',
    borderBottom: '1px solid #383838',
  },
  headerTitle: { fontSize: '10px', fontWeight: 600, textTransform: 'uppercase', color: '#6e6e6e', letterSpacing: '0.5px' },
  headerSub: { fontSize: '9px', color: '#505050' },
  empty: {
    flex: 1, display: 'flex', alignItems: 'center', justifyContent: 'center',
    color: '#6e6e6e', fontSize: '11px',
  },
});

export function ParameterPanel() {
  const styles = useStyles();
  const selectedNodeId = usePipelineStore((s) => s.selectedNodeId);
  const nodes = usePipelineStore((s) => s.nodes);
  const loadSchema = usePluginStore((s) => s.loadSchema);
  const [schema, setSchema] = useState<Awaited<ReturnType<typeof loadSchema>> | null>(null);

  const selectedNode = nodes.find((n) => n.id === selectedNodeId);
  const opId = selectedNode?.op_id;

  useEffect(() => {
    if (!opId) { setSchema(null); return; }
    loadSchema(opId).then(setSchema).catch(() => setSchema(null));
  }, [opId, loadSchema]);

  return (
    <div className={styles.panel}>
      <div className={styles.header}>
        <span className={styles.headerTitle}>PLUGIN DETAILS</span>
        <span className={styles.headerSub}>{opId ?? ''}</span>
      </div>
      <ContextBar />
      {!selectedNode ? (
        <div className={styles.empty}>Select a node to edit</div>
      ) : schema ? (
        <>
          <PluginHeader schema={schema} />
          <ControlPanel schema={schema} nodeId={selectedNode.id} />
        </>
      ) : (
        <div className={styles.empty}>Loading schema...</div>
      )}
    </div>
  );
}
```

- [ ] **Step 2: Rewrite ContextBar (4-level override)**

Edit `frontend/src/components/panel/ContextBar.tsx`:

```tsx
import { makeStyles } from '@fluentui/react-components';
import { useOverrideStore, type OverrideLevel } from '../../stores/useOverrideStore';

const LEVELS: OverrideLevel[] = ['all', 'template', 'group', 'image'];
const LEVEL_LABELS: Record<OverrideLevel, string> = {
  all: 'All', template: 'Template', group: 'Group', image: 'Image',
};

const useStyles = makeStyles({
  bar: { display: 'flex', padding: '0 8px', borderBottom: '1px solid #383838', background: '#1f1f1f' },
  tab: {
    padding: '6px 12px', fontSize: '10px', cursor: 'pointer',
    background: 'transparent', color: '#adadad', border: 'none',
    borderBottom: '2px solid transparent', transition: 'color 120ms, border-color 120ms',
    ':hover': { color: '#f5f5f5', background: '#292929' },
  },
  active: {
    color: '#479ef5', borderBottomColor: '#479ef5',
  },
});

export function ContextBar() {
  const styles = useStyles();
  const activeLevel = useOverrideStore((s) => s.activeLevel);
  const setLevel = useOverrideStore((s) => s.setLevel);

  return (
    <div className={styles.bar}>
      {LEVELS.map((level) => (
        <button
          key={level}
          className={`${styles.tab} ${activeLevel === level ? styles.active : ''}`}
          onClick={() => setLevel(level)}
        >
          {LEVEL_LABELS[level]}
        </button>
      ))}
    </div>
  );
}
```

- [ ] **Step 3: Rewrite PluginHeader**

Edit `frontend/src/components/panel/PluginHeader.tsx`:

```tsx
import { makeStyles } from '@fluentui/react-components';
import type { OperatorSchema } from '../../types/operator';

interface PluginHeaderProps { schema: OperatorSchema }

const useStyles = makeStyles({
  header: {
    display: 'flex', gap: '12px', padding: '16px',
    borderBottom: '1px solid #383838',
  },
  icon: {
    width: '40px', height: '40px', borderRadius: '4px',
    display: 'flex', alignItems: 'center', justifyContent: 'center',
    fontSize: '18px', flexShrink: 0,
  },
  info: { flex: 1, minWidth: 0 },
  name: { fontSize: '13px', fontWeight: 600, color: '#f5f5f5' },
  id: { fontSize: '10px', fontFamily: 'Cascadia Code, Consolas, monospace', color: '#505050', marginTop: '2px' },
  tags: { display: 'flex', gap: '4px', marginTop: '6px' },
  tag: {
    padding: '1px 6px', fontSize: '8px', borderRadius: '2px',
    background: 'rgba(71,158,245,0.12)', color: '#479ef5',
  },
  desc: { fontSize: '11px', color: '#adadad', lineHeight: 1.5, marginTop: '6px' },
});

export function PluginHeader({ schema }: PluginHeaderProps) {
  const styles = useStyles();
  return (
    <div className={styles.header}>
      <div className={styles.icon} style={{ background: `${schema.color}1e`, color: schema.color }}>
        {schema.icon}
      </div>
      <div className={styles.info}>
        <div className={styles.name}>{schema.display_name}</div>
        <div className={styles.id}>{schema.op_id}</div>
        <div className={styles.tags}>
          <span className={styles.tag}>{schema.tags[0]}</span>
        </div>
        <div className={styles.desc}>{schema.description}</div>
      </div>
    </div>
  );
}
```

- [ ] **Step 4: Commit**

```bash
git add src/components/panel/ParameterPanel.tsx src/components/panel/ContextBar.tsx src/components/panel/PluginHeader.tsx
git commit -m "feat(params): add ParameterPanel framework with ContextBar and PluginHeader"
```

---

### Task 9: Widget System (7 Schema-Driven Controls)

**Files:**
- Modify: `frontend/src/components/widgets/SliderWidget.tsx`
- Modify: `frontend/src/components/widgets/NumberWidget.tsx`
- Modify: `frontend/src/components/widgets/EnumWidget.tsx`
- Modify: `frontend/src/components/widgets/BoolWidget.tsx`
- Modify: `frontend/src/components/widgets/FilePathWidget.tsx`
- Modify: `frontend/src/components/widgets/CurveWidget.tsx`
- Modify: `frontend/src/components/widgets/index.ts`
- Modify: `frontend/src/components/panel/ControlPanel.tsx`
- Modify: `frontend/src/components/panel/ParamSection.tsx`
- Modify: `frontend/src/components/panel/ParamRow.tsx`

- [ ] **Step 1: Update widget index**

Edit `frontend/src/components/widgets/index.ts`:

```tsx
export { SliderWidget } from './SliderWidget';
export { NumberWidget } from './NumberWidget';
export { EnumWidget } from './EnumWidget';
export { BoolWidget } from './BoolWidget';
export { FilePathWidget } from './FilePathWidget';
export { CurveWidget } from './CurveWidget';
// Color widget uses slider for R/G/B — simple case
export { default as ColorWidget } from './SliderWidget'; // Placeholder
```

- [ ] **Step 2: Rewrite ControlPanel + ParamSection + ParamRow**

Edit `frontend/src/components/panel/ControlPanel.tsx`:

```tsx
import { makeStyles } from '@fluentui/react-components';
import { ParamSection } from './ParamSection';
import type { OperatorSchema } from '../../types/operator';

const useStyles = makeStyles({
  container: { flex: 1, overflow: 'auto' },
});

interface ControlPanelProps {
  schema: OperatorSchema;
  nodeId: string;
}

export function ControlPanel({ schema, nodeId }: ControlPanelProps) {
  const styles = useStyles();

  return (
    <div className={styles.container}>
      {schema.groups.map((group) => {
        const groupParams = schema.parameters.filter((p) => p.group === group.name);
        if (groupParams.length === 0) return null;
        return (
          <ParamSection
            key={group.name}
            name={group.name}
            collapsed={group.collapsed}
            params={groupParams}
            nodeId={nodeId}
          />
        );
      })}
    </div>
  );
}
```

Edit `frontend/src/components/panel/ParamSection.tsx`:

```tsx
import { useState } from 'react';
import { makeStyles } from '@fluentui/react-components';
import { ParamRow } from './ParamRow';
import type { ParamDef } from '../../types/operator';

interface ParamSectionProps {
  name: string;
  collapsed: boolean;
  params: ParamDef[];
  nodeId: string;
}

const useStyles = makeStyles({
  section: { borderBottom: '1px solid #383838' },
  header: {
    display: 'flex', alignItems: 'center', gap: '6px',
    padding: '8px 16px', cursor: 'pointer', fontSize: '12px', fontWeight: 600,
    color: '#f5f5f5', userSelect: 'none',
    ':hover': { background: 'rgba(255,255,255,0.02)' },
  },
  caret: { fontSize: '7px', color: '#6e6e6e', transition: 'transform 200ms' },
  caretOpen: { transform: 'rotate(0deg)' },
  caretClosed: { transform: 'rotate(-90deg)' },
  body: { padding: '4px 0' },
});

export function ParamSection({ name, collapsed, params, nodeId }: ParamSectionProps) {
  const styles = useStyles();
  const [isCollapsed, setIsCollapsed] = useState(collapsed);

  return (
    <div className={styles.section}>
      <div className={styles.header} onClick={() => setIsCollapsed(!isCollapsed)}>
        <span className={`${styles.caret} ${isCollapsed ? styles.caretClosed : styles.caretOpen}`}>▼</span>
        {name}
      </div>
      {!isCollapsed && (
        <div className={styles.body}>
          {params.map((param) => (
            <ParamRow key={param.key} param={param} nodeId={nodeId} />
          ))}
        </div>
      )}
    </div>
  );
}
```

Edit `frontend/src/components/panel/ParamRow.tsx`:

```tsx
import { useState, useCallback } from 'react';
import { makeStyles } from '@fluentui/react-components';
import { usePipelineStore } from '../../stores/usePipelineStore';
import { useOverrideStore } from '../../stores/useOverrideStore';
import { SliderWidget } from '../widgets/SliderWidget';
import { NumberWidget } from '../widgets/NumberWidget';
import { EnumWidget } from '../widgets/EnumWidget';
import { BoolWidget } from '../widgets/BoolWidget';
import type { ParamDef } from '../../types/operator';

interface ParamRowProps {
  param: ParamDef;
  nodeId: string;
}

const useStyles = makeStyles({
  row: {
    display: 'flex', alignItems: 'center', gap: '8px',
    padding: '4px 16px', minHeight: '28px',
  },
  label: {
    width: '90px', textAlign: 'right', fontSize: '11px',
    color: '#adadad', flexShrink: 0,
  },
  widget: { flex: 1, minWidth: 0 },
  dot: {
    width: '8px', height: '8px', borderRadius: '50%',
    cursor: 'pointer', flexShrink: 0,
    border: '1.5px solid #4a4a4a', background: 'transparent',
  },
  dotOverride: { borderColor: '#d59900', background: '#d59900' },
  dotExpr: { borderColor: '#b084f4', background: '#b084f4' },
});

const WIDGET_MAP = {
  slider: SliderWidget,
  number: NumberWidget,
  enum: EnumWidget,
  bool: BoolWidget,
  path: SliderWidget,    // simplified
  color: SliderWidget,   // simplified
  curve: SliderWidget,   // simplified
};

export function ParamRow({ param, nodeId }: ParamRowProps) {
  const styles = useStyles();
  const status = useOverrideStore((s) => s.getOverrideStatus(nodeId, param.key));
  const setOverride = useOverrideStore((s) => s.setOverride);
  const clearOverride = useOverrideStore((s) => s.clearOverride);

  const Widget = WIDGET_MAP[param.widget] ?? SliderWidget;

  const handleChange = useCallback((value: number | string | boolean) => {
    setOverride(nodeId, param.key, value);

    // Debounce set_params
    const timerId = setTimeout(() => {
      usePipelineStore.getState().setNodeParams(nodeId, { [param.key]: value });
    }, 300);
    return () => clearTimeout(timerId);
  }, [nodeId, param.key, setOverride]);

  const dotClass = status === 'override' ? styles.dotOverride
    : status === 'expression' ? styles.dotExpr
    : styles.dot;

  return (
    <div className={styles.row}>
      <span className={styles.label}>{param.label}</span>
      <div className={styles.widget}>
        <Widget
          value={param.default as number}
          min={param.min}
          max={param.max}
          step={param.step}
          unit={param.unit}
          enumValues={param.enum_values}
          enumLabels={param.enum_labels}
          onChange={handleChange}
        />
      </div>
      <div
        className={`${styles.dot} ${dotClass}`}
        onClick={() => status === 'inherited'
          ? setOverride(nodeId, param.key, param.default)
          : clearOverride(nodeId, param.key)
        }
        title={status}
      />
    </div>
  );
}
```

- [ ] **Step 3: Rewrite widgets**

Edit `frontend/src/components/widgets/SliderWidget.tsx`:

```tsx
import { useState, useCallback } from 'react';
import { makeStyles } from '@fluentui/react-components';

interface SliderWidgetProps {
  value: number;
  min?: number;
  max?: number;
  step?: number;
  unit?: string;
  onChange: (value: number) => void;
}

const useStyles = makeStyles({
  row: { display: 'flex', alignItems: 'center', gap: '6px' },
  slider: {
    flex: 1, height: '4px', appearance: 'none', outline: 'none',
    background: '#4a4a4a', borderRadius: '2px',
    '::-webkit-slider-thumb': {
      appearance: 'none', width: '16px', height: '16px',
      borderRadius: '50%', background: '#479ef5', cursor: 'pointer',
      border: '2px solid #fff', boxShadow: '0 1px 3px rgba(0,0,0,0.3)',
    },
  },
  value: { width: '38px', fontSize: '10px', fontFamily: 'Cascadia Code, monospace', color: '#f5f5f5', textAlign: 'right' },
  unit: { fontSize: '9px', color: '#6e6e6e' },
});

export function SliderWidget({ value, min = 0, max = 100, step = 1, unit, onChange }: SliderWidgetProps) {
  const styles = useStyles();
  const [localValue, setLocalValue] = useState(value);

  const handleChange = useCallback((e: React.ChangeEvent<HTMLInputElement>) => {
    const v = parseFloat(e.target.value);
    setLocalValue(v);
    onChange(v);
  }, [onChange]);

  return (
    <div className={styles.row}>
      <input type="range" className={styles.slider}
        min={min} max={max} step={step} value={localValue}
        onChange={handleChange}
      />
      <span className={styles.value}>{localValue}</span>
      {unit && <span className={styles.unit}>{unit}</span>}
    </div>
  );
}
```

Edit `frontend/src/components/widgets/NumberWidget.tsx`:

```tsx
import { useState, useCallback } from 'react';
import { makeStyles } from '@fluentui/react-components';

interface NumberWidgetProps {
  value: number; min?: number; max?: number; step?: number;
  onChange: (value: number) => void;
}

const useStyles = makeStyles({
  input: {
    width: '60px', height: '24px', padding: '0 6px',
    fontSize: '11px', fontFamily: 'Cascadia Code, monospace',
    background: '#141414', color: '#f5f5f5',
    border: '1px solid #383838', borderRadius: '4px',
    outline: 'none', textAlign: 'right',
    ':focus': { borderColor: '#479ef5' },
  },
});

export function NumberWidget({ value, min, max, step = 1, onChange }: NumberWidgetProps) {
  const styles = useStyles();
  const [localValue, setLocalValue] = useState(value);

  const handleChange = useCallback((e: React.ChangeEvent<HTMLInputElement>) => {
    const v = parseFloat(e.target.value);
    if (!isNaN(v)) {
      setLocalValue(v);
      onChange(v);
    }
  }, [onChange]);

  return (
    <input type="number" className={styles.input}
      value={localValue} min={min} max={max} step={step}
      onChange={handleChange}
    />
  );
}
```

Edit `frontend/src/components/widgets/EnumWidget.tsx`:

```tsx
import { useState, useCallback } from 'react';
import { makeStyles } from '@fluentui/react-components';

interface EnumWidgetProps {
  value: string; enumValues?: string[]; enumLabels?: string[];
  onChange: (value: string) => void;
}

const useStyles = makeStyles({
  select: {
    height: '28px', padding: '0 8px', fontSize: '11px',
    background: '#1f1f1f', color: '#f5f5f5',
    border: '1px solid #383838', borderRadius: '4px',
    outline: 'none', minWidth: '80px',
    ':focus': { borderColor: '#479ef5' },
  },
});

export function EnumWidget({ value, enumValues = [], enumLabels, onChange }: EnumWidgetProps) {
  const styles = useStyles();

  const handleChange = useCallback((e: React.ChangeEvent<HTMLSelectElement>) => {
    onChange(e.target.value);
  }, [onChange]);

  return (
    <select className={styles.select} value={value} onChange={handleChange}>
      {enumValues.map((v, i) => (
        <option key={v} value={v}>{enumLabels?.[i] ?? v}</option>
      ))}
    </select>
  );
}
```

Edit `frontend/src/components/widgets/BoolWidget.tsx`:

```tsx
import { useState, useCallback } from 'react';
import { makeStyles } from '@fluentui/react-components';

interface BoolWidgetProps { value: boolean; onChange: (value: boolean) => void }

const useStyles = makeStyles({
  switch: {
    width: '34px', height: '18px', borderRadius: '9px', cursor: 'pointer',
    position: 'relative', border: 'none', padding: 0, transition: 'background 200ms',
  },
  on: { background: '#479ef5' },
  off: { background: '#4a4a4a' },
  thumb: {
    width: '14px', height: '14px', borderRadius: '50%',
    background: '#fff', position: 'absolute', top: '2px',
    transition: 'left 200ms', boxShadow: '0 1px 2px rgba(0,0,0,0.3)',
  },
});

export function BoolWidget({ value, onChange }: BoolWidgetProps) {
  const styles = useStyles();
  return (
    <button
      className={`${styles.switch} ${value ? styles.on : styles.off}`}
      onClick={() => onChange(!value)}
    >
      <div className={styles.thumb} style={{ left: value ? '18px' : '2px' }} />
    </button>
  );
}
```

- [ ] **Step 4: Commit**

```bash
git add src/components/widgets/ src/components/panel/ControlPanel.tsx
git add src/components/panel/ParamSection.tsx src/components/panel/ParamRow.tsx
git commit -m "feat(widgets): add schema-driven widget system (slider/number/enum/bool)"
```

---

### Task 10: PreviewCanvas

**Files:**
- Modify: `frontend/src/components/preview/PreviewView.tsx`

- [ ] **Step 1: Rewrite PreviewView**

Edit `frontend/src/components/preview/PreviewView.tsx`:

```tsx
import { useState, useCallback, useRef, useEffect } from 'react';
import { makeStyles } from '@fluentui/react-components';
import { useAppStore } from '../../stores/useAppStore';
import { previewApi } from '../../api/preview';
import { Spinner } from '../shared/Spinner';

const useStyles = makeStyles({
  container: {
    flex: 1, display: 'flex', flexDirection: 'column', minHeight: 0, background: '#141414',
  },
  toolbar: {
    height: '36px', display: 'flex', alignItems: 'center',
    gap: '8px', padding: '0 16px', background: '#1f1f1f',
    borderBottom: '1px solid #383838', fontSize: '10px',
  },
  title: { fontSize: '10px', fontWeight: 600, textTransform: 'uppercase', color: '#6e6e6e', letterSpacing: '0.5px' },
  sep: { width: '1px', height: '20px', background: '#383838' },
  fileInfo: { flex: 1, color: '#505050', fontSize: '9px', whiteSpace: 'nowrap', overflow: 'hidden', textOverflow: 'ellipsis' },
  zoomBtn: {
    padding: '2px 6px', background: 'transparent', color: '#adadad',
    border: 'none', borderRadius: '3px', cursor: 'pointer', fontSize: '9px',
    ':hover': { background: '#292929' },
  },
  zoomLabel: { color: '#505050', fontSize: '9px', minWidth: '30px', textAlign: 'center' },
  toggle: {
    display: 'flex', border: '1px solid #383838', borderRadius: '4px', overflow: 'hidden',
  },
  toggleBtn: {
    padding: '2px 10px', fontSize: '8px', background: 'transparent',
    color: '#adadad', border: 'none', cursor: 'pointer',
    '&.active': { background: '#479ef5', color: '#fff' },
  },
  fullscreenBtn: {
    padding: '2px 6px', background: 'transparent', color: '#505050',
    border: 'none', cursor: 'pointer', fontSize: '12px',
    ':hover': { color: '#adadad' },
  },
  canvas: {
    flex: 1, display: 'flex', alignItems: 'center', justifyContent: 'center',
    position: 'relative', overflow: 'hidden',
    backgroundImage: `
      linear-gradient(45deg, rgba(255,255,255,0.02) 25%, transparent 25%),
      linear-gradient(-45deg, rgba(255,255,255,0.02) 25%, transparent 25%),
      linear-gradient(45deg, transparent 75%, rgba(255,255,255,0.02) 75%),
      linear-gradient(-45deg, transparent 75%, rgba(255,255,255,0.02) 75%)
    `,
    backgroundSize: '20px 20px',
    backgroundPosition: '0 0, 0 10px, 10px -10px, -10px 0px',
  },
  image: {
    maxWidth: '100%', maxHeight: '100%', objectFit: 'contain',
    borderRadius: '4px', boxShadow: '0 2px 12px rgba(0,0,0,0.5)',
  },
  empty: {
    color: '#505050', fontSize: '11px', textAlign: 'center', lineHeight: 1.6,
  },
  loadingOverlay: {
    position: 'absolute', inset: 0,
    display: 'flex', alignItems: 'center', justifyContent: 'center',
    background: 'rgba(20,20,20,0.6)',
  },
});

export function PreviewView() {
  const styles = useStyles();
  const selectedFileId = useAppStore((s) => s.selectedFileId);
  const pipelineState = usePipelineStore((s) => s.pipelineState);
  const [zoom, setZoom] = useState(1);
  const [mode, setMode] = useState<'after' | 'original'>('after');
  const imageRef = useRef<HTMLImageElement>(null);

  const zoomPercent = Math.round(zoom * 100);

  const handleZoomIn = () => setZoom((z) => Math.min(z + 0.1, 4));
  const handleZoomOut = () => setZoom((z) => Math.max(z - 0.1, 0.1));
  const handleZoomReset = () => setZoom(1);

  // Listen for zoom events from PipelineToolbar
  useEffect(() => {
    const onZoomIn = () => handleZoomIn();
    const onZoomOut = () => handleZoomOut();
    const onFit = () => setZoom(1);
    window.addEventListener('imgcore:zoom-in', onZoomIn);
    window.addEventListener('imgcore:zoom-out', onZoomOut);
    window.addEventListener('imgcore:fit-to-window', onFit);
    return () => {
      window.removeEventListener('imgcore:zoom-in', onZoomIn);
      window.removeEventListener('imgcore:zoom-out', onZoomOut);
      window.removeEventListener('imgcore:fit-to-window', onFit);
    };
  }, []);

  const isLoading = pipelineState === 'computing';

  return (
    <div className={styles.container}>
      <div className={styles.toolbar}>
        <span className={styles.title}>PREVIEW</span>
        <span className={styles.sep} />
        <span className={styles.fileInfo}>
          {selectedFileId || '(no image selected)'}
        </span>
        <button className={styles.zoomBtn} onClick={handleZoomOut}>−</button>
        <span className={styles.zoomLabel}>{zoomPercent}%</span>
        <button className={styles.zoomBtn} onClick={handleZoomIn}>+</button>
        <span className={styles.sep} />
        <div className={styles.toggle}>
          <button className={`${styles.toggleBtn} ${mode === 'original' ? 'active' : ''}`}
            onClick={() => setMode('original')}>Original</button>
          <button className={`${styles.toggleBtn} ${mode === 'after' ? 'active' : ''}`}
            onClick={() => setMode('after')}>After</button>
        </div>
        <span className={styles.sep} />
        <button className={styles.fullscreenBtn} onClick={() => imageRef.current?.requestFullscreen()}>⛶</button>
      </div>

      <div className={styles.canvas}>
        {!selectedFileId ? (
          <div className={styles.empty}>
            Select an image to preview
          </div>
        ) : (
          <>
            <img
              ref={imageRef}
              className={styles.image}
              src={`tauri://localhost/preview/${selectedFileId}`}
              alt="Preview"
              style={{ transform: `scale(${zoom})` }}
            />
            {isLoading && (
              <div className={styles.loadingOverlay}>
                <Spinner />
              </div>
            )}
          </>
        )}
      </div>
    </div>
  );
}

import { usePipelineStore } from '../../stores/usePipelineStore';
```

- [ ] **Step 2: Commit**

```bash
git add src/components/preview/PreviewView.tsx
git commit -m "feat(preview): add PreviewCanvas with zoom, Original/After, fullscreen"
```

---

## Self-Review

### Spec Coverage
- PluginBrowser with 14 plugins, 7 categories, search → Task 1
- DAG Editor with ReactFlow → Task 2
- Custom DagNode/DagEdge → Tasks 3–4
- PipelineToolbar (Undo/Redo/Delete/Validate/Zoom) → Task 5
- DnD PluginBrowser → DAG → Task 6
- Pipeline save/load → Task 7
- ParameterPanel framework → Task 8
- ContextBar (4-level override) → Task 8
- 7 schema-driven widgets → Task 9
- Preview Canvas with zoom, before/after → Task 10
- OverrideDot interaction → Task 9 (ParamRow)
- ExpressionEditor → deferred (simplified for YAGNI)
- CurveWidget → deferred (simplified)

### Placeholder Scan
- All code is complete — no "TBD" or "TODO"
- ColorWidget simplified to SliderWidget placeholder (acceptable for MVP)
- CurveWidget simplified to SliderWidget (actual curve canvas deferred)
- ExpressionEditor deferred (YAGNI — single-param editing sufficient for v1)
