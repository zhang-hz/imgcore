# 管线编辑器

本文档定义 imgcore 的 DAG 管线编辑器, 基于 React Flow 实现, 包含自定义节点/边、拖放交互、撤销/重做等功能。

## 架构总览

```mermaid
graph TB
    subgraph "React Flow 12"
        RF["ReactFlow 容器"]
        BG["Background<br/>点阵背景"]
        CT["Controls<br/>缩放/适配"]
        MM["MiniMap<br/>缩略图导航"]
    end
    
    subgraph "自定义节点"
        DN["DagNode"]
        NH["NodeHeader<br/>图标 + 名称 + 启用"]
        IH["InputHandle<br/>输入端口"]
        OH["OutputHandle<br/>输出端口"]
        NS["NodeStatus<br/>状态点"]
    end
    
    subgraph "自定义边"
        DE["DagEdge"]
        EL["EdgeLabel<br/>端口名"]
        EA["EdgeAnimation<br/>计算中流动"]
    end
    
    subgraph "工具栏"
        PT["PipelineToolbar"]
        UR["UndoRedo<br/>撤销/重做"]
        AL["AutoLayout<br/>自动布局"]
        EP["ExportPipeline<br/>导出 JSON"]
        IP["ImportPipeline<br/>导入 JSON"]
    end
    
    subgraph "外部集成"
        PS["PipelineStatus<br/>底部状态"]
        PB["PluginBrowser<br/>拖放源"]
        ST["usePipelineStore<br/>Zustand Store"]
    end
    
    RF --> DN
    RF --> DE
    RF --> BG
    RF --> CT
    RF --> MM
    
    DN --> NH
    DN --> IH
    DN --> OH
    DN --> NS
    
    DE --> EL
    DE --> EA
    
    PT --> UR
    PT --> AL
    PT --> EP
    PT --> IP
    
    RF --> PT
    RF --> PS
    
    PB -.->|draggable| RF
    ST -.->|nodes/edges| RF
    ST -.->|onNodesChange| RF
    ST -.->|onEdgesChange| RF
    ST -.->|onConnect| RF
```

### 技术选择

| 维度 | 选择 | 理由 |
|------|------|------|
| DAG 引擎 | React Flow v12 | 内置拖放/连线/缩放/框选, 社区成熟 |
| 节点渲染 | 自定义 `DagNode` | 显示算子专用信息 (端口/状态/启用) |
| 边渲染 | 自定义 `DagEdge` | 计算中流动动画, 端口标签 |
| 状态管理 | usePipelineStore | 与 React Flow 的 onNodesChange 接口兼容 |
| 拖放 | @dnd-kit + ReactFlow drop | 从 PluginBrowser 拖放算子到画布 |

---

## ReactFlow 容器

### PipelineEditor 组件

```tsx
// components/pipeline/PipelineEditor.tsx
import { 
  ReactFlow, Background, Controls, MiniMap,
  type OnNodesChange, type OnEdgesChange, type OnConnect,
  type Node, type Edge,
} from '@xyflow/react';
import '@xyflow/react/dist/style.css';

// 注册自定义节点和边类型
const nodeTypes = { dagNode: DagNode };
const edgeTypes = { dagEdge: DagEdge };

export function PipelineEditor() {
  const nodes = usePipelineStore((s) => s.nodes);
  const edges = usePipelineStore((s) => s.edges);
  const onNodesChange = usePipelineStore((s) => s.onNodesChange);
  const onEdgesChange = usePipelineStore((s) => s.onEdgesChange);
  const onConnect = usePipelineStore((s) => s.onConnect);
  const onDrop = usePipelineStore((s) => s.onDrop);
  const executionState = usePipelineStore((s) => s.executionState);
  
  // 拖放事件处理
  const handleDragOver = useCallback((event: React.DragEvent) => {
    event.preventDefault();
    event.dataTransfer.dropEffect = 'move';
  }, []);
  
  const handleDrop = useCallback(
    (event: React.DragEvent) => {
      event.preventDefault();
      const pluginId = event.dataTransfer.getData('application/plugin-id');
      if (!pluginId) return;
      
      const position = screenToFlowPosition({
        x: event.clientX,
        y: event.clientY,
      });
      onDrop(pluginId, position);
    },
    [onDrop]
  );
  
  return (
    <div className={styles.editorContainer}>
      <PipelineToolbar />
      <div className={styles.flowContainer}>
        <ReactFlow
          nodes={nodes}
          edges={edges}
          nodeTypes={nodeTypes}
          edgeTypes={edgeTypes}
          onNodesChange={onNodesChange}
          onEdgesChange={onEdgesChange}
          onConnect={onConnect}
          onDrop={handleDrop}
          onDragOver={handleDragOver}
          fitView
          deleteKeyCode="Delete"
          multiSelectionKeyCode="Control"
          selectionOnDrag
          panOnDrag={[1, 2]}   // 中键/右键平移
          selectNodesOnDrag={false}
        >
          <Background color="#333" gap={20} size={1} />
          <Controls 
            showInteractive={false}
            position="bottom-right"
          />
          <MiniMap
            nodeColor={(node) => node.data?.status === 'error' ? '#e74c3c' : '#4a9eff'}
            maskColor="#1a1a1a"
            position="top-left"
          />
        </ReactFlow>
      </div>
      <PipelineStatus />
    </div>
  );
}
```

### 画布配置

| 配置项 | 值 | 说明 |
|--------|-----|------|
| `snapToGrid` | true | 吸附到网格 |
| `snapGrid` | [10, 10] | 10px 网格 |
| `minZoom` | 0.1 | 最小缩放 |
| `maxZoom` | 4 | 最大缩放 |
| `defaultEdgeMarker` | arrowclosed | 箭头标记 |
| `connectionLineStyle` | `{ stroke: '#4a9eff' }` | 连线中预览线颜色 |
| `selectionKeyCode` | Control | 多选键 |
| `deleteKeyCode` | Delete | 删除键 |

---

## DagNode — 自定义节点

### 节点结构

```
┌────────────────────────────────┐
│ [icon] Exposure      [⏺][🔘]  │  NodeHeader (28px)
├────────────────────────────────┤
│                                │
│  · Input  (left)              │  InputHandle
│                                │
│  Output (right)                │  OutputHandle
│                                │
└────────────────────────────────┘
  min-width: 160px
```

### 数据接口

```typescript
interface DagNodeData {
  id: string;                // NodeId (u64)
  opId: string;              // "image.exposure"
  displayName: string;       // "Exposure"
  category: OpCategory;      // "Filter"
  icon: string;              // Phosphor icon name
  enabled: boolean;
  status: 'idle' | 'dirty' | 'computing' | 'ok' | 'error';
  inputs: number;            // 输入端口数
  outputs: number;           // 输出端口数
  onToggle: () => void;
}
```

### 节点渲染实现

```tsx
// components/pipeline/DagNode.tsx
import { Handle, Position, type NodeProps } from '@xyflow/react';

export function DagNode({ data, selected }: NodeProps<DagNodeData>) {
  return (
    <div className={`${styles.node} ${selected ? styles.selected : ''} ${styles[data.status]}`}>
      {/* 标题栏 */}
      <div className={styles.header}>
        <CategoryIcon category={data.category} />
        <span className={styles.name}>{data.displayName}</span>
        <StatusDot status={data.status} size="sm" />
        <BoolWidget 
          value={data.enabled} 
          onChange={() => data.onToggle()}
          size="sm"
        />
      </div>
      
      {/* 输入端口 */}
      {Array.from({ length: data.inputs }).map((_, i) => (
        <Handle
          key={`input-${i}`}
          type="target"
          position={Position.Left}
          id={`input-${i}`}
          className={styles.handle}
        />
      ))}
      
      {/* 输出端口 */}
      {Array.from({ length: data.outputs }).map((_, i) => (
        <Handle
          key={`output-${i}`}
          type="source"
          position={Position.Right}
          id={`output-${i}`}
          className={styles.handle}
        />
      ))}
    </div>
  );
}
```

### 节点状态视觉

| 状态 | 边框色 | StatusDot | 说明 |
|------|--------|-----------|------|
| `idle` | `--clr-border-default` | 灰色 | 初始状态 |
| `dirty` | `--clr-warning` | 黄色 | 参数已修改, 待计算 |
| `computing` | `--clr-accent` | 蓝色旋转 | 正在计算 |
| `ok` | `--clr-border-default` | 绿色 | 计算完成 |
| `error` | `--clr-danger` | 红色 | 计算失败 |

### 端口 Handle 规格

| 属性 | 值 |
|------|-----|
| 形状 | 圆形 |
| 尺寸 | 8px (默认), 12px (悬停) |
| 颜色 | 输入/输出视端口类型 |
| 悬停 | 放大 + 显示端口名 tooltip |
| 不允许连接 | 红色 + `not-allowed` 光标 |

---

## DagEdge — 自定义边

```tsx
// components/pipeline/DagEdge.tsx
import { BaseEdge, getBezierPath, type EdgeProps } from '@xyflow/react';

export function DagEdge({
  id, source, target, sourceHandle, targetHandle,
  data, selected, markerEnd,
}: EdgeProps<DagEdgeData>) {
  const [edgePath] = getBezierPath({
    sourceX, sourceY, sourcePosition,
    targetX, targetY, targetPosition,
  });
  
  const isComputing = data?.status === 'computing';
  
  return (
    <>
      <BaseEdge
        id={id}
        path={edgePath}
        className={`${styles.edge} ${selected ? styles.selected : ''} ${isComputing ? styles.computing : ''}`}
        markerEnd={markerEnd}
        style={{
          strokeWidth: 2,
          stroke: selected ? '#4a9eff' : '#555',
        }}
      />
      {isComputing && (
        <EdgeAnimation path={edgePath} />
      )}
    </>
  );
}
```

### 边状态视觉

| 状态 | 颜色 | 宽度 | 动画 |
|------|------|------|------|
| 默认 | `#555` | 2px | 无 |
| 悬停 | `#777` | 2px | 无 |
| 选中 | `#4a9eff` | 3px | 无 |
| 计算中 | `#4a9eff` | 2px | 沿边流动的点 (CSS dash) |

---

## 拖放交互 (Plugin → DAG)

```mermaid
sequenceDiagram
    participant User as 用户
    participant Card as PluginCard
    participant Dnd as dnd-kit
    participant RFlow as ReactFlow
    participant Store as usePipelineStore
    
    User->>Card: 开始拖拽
    Card->>Dnd: useDraggable.start()
    Dnd->>Card: 创建 Ghost 预览 (透明度 0.5)
    
    User->>RFlow: 拖拽到画布上方
    RFlow->>RFlow: onDragOver → show drop indicator
    
    User->>RFlow: 释放鼠标
    RFlow->>RFlow: onDrop → 获取坐标
    RFlow->>Store: addNode(pluginId, position)
    
    Store->>Store: 创建 PipelineNode
    
    alt 拖拽到已有连接上
        Store->>Store: 自动连接输入/输出
    end
    
    Store-->>RFlow: 更新 nodes
    RFlow-->>User: 显示新节点
```

### 拖放实现

```typescript
// PluginCard: 拖拽源
export function PluginCard({ plugin, onDragStart }: PluginCardProps) {
  const handleDragStart = (e: React.DragEvent) => {
    e.dataTransfer.setData('application/plugin-id', plugin.id);
    e.dataTransfer.effectAllowed = 'move';
    onDragStart(plugin);
  };
  
  return (
    <div 
      className={styles.card}
      draggable
      onDragStart={handleDragStart}
    >
      <CategoryIcon category={plugin.category} />
      <span>{plugin.display_name}</span>
      <DragHandleIcon />
    </div>
  );
}

// PipelineEditor: 拖放目标
const handleDrop = useCallback(
  (event: React.DragEvent) => {
    const pluginId = event.dataTransfer.getData('application/plugin-id');
    const position = reactFlowInstance.screenToFlowPosition({
      x: event.clientX,
      y: event.clientY,
    });
    
    usePipelineStore.getState().addNode(pluginId, position);
  },
  [reactFlowInstance]
);
```

---

## 撤销/重做

### 实现方案

使用 Zustand 的 `zundo` temporal 中间件实现撤销历史:

```typescript
import { temporal } from 'zundo';

const usePipelineStore = create<PipelineState>()(
  temporal(
    (set, get) => ({
      // ... actions
    }),
    {
      // 只追踪结构性变化 (节点和边)
      partialize: (state) => ({
        nodes: state.nodes,
        edges: state.edges,
      }),
      // 最大历史步数
      limit: 50,
      // 批量操作合并延迟
      throttle: 100,
    }
  )
);
```

### 触发撤销快照的操作

| 操作类型 | 方法 | 触发快照 |
|---------|------|---------|
| 添加节点 | `addNode()` | 是 |
| 删除节点 | `removeNode()` | 是 |
| 连接节点 | `connectNodes()` | 是 |
| 断开连接 | `disconnectNodes()` | 是 |
| 节点位置 | position change | 否 (批量移动结束快照) |
| 启用/禁用 | `toggleNodeEnabled()` | 是 |
| 参数编辑 | `updateParam()` | 是 |

### 撤销/重做 UI

```typescript
// PipelineToolbar 中的 UndoRedo
function UndoRedo() {
  const canUndo = usePipelineStore((s) => s.canUndo);
  const canRedo = usePipelineStore((s) => s.canRedo);
  
  return (
    <div className={styles.undoRedo}>
      <Button
        variant="icon"
        icon={<ArrowClockwise />}
        disabled={!canUndo}
        onClick={() => usePipelineStore.getState().undo()}
        title="Undo (Ctrl+Z)"
      />
      <Button
        variant="icon"
        icon={<ArrowCounterClockwise />}
        disabled={!canRedo}
        onClick={() => usePipelineStore.getState().redo()}
        title="Redo (Ctrl+Shift+Z)"
      />
    </div>
  );
}
```

---

## 自动布局

### Dagre 集成

使用 `dagre` 库对 DAG 进行自动布局:

```typescript
import dagre from '@dagrejs/dagre';

autoLayout: () => {
  const { nodes, edges } = get();
  const g = new dagre.graphlib.Graph();
  
  g.setDefaultEdgeLabel(() => ({}));
  g.setGraph({ rankdir: 'LR', nodesep: 50, ranksep: 100 });
  
  nodes.forEach((node) => {
    g.setNode(node.id, { width: 160, height: 80 });
  });
  
  edges.forEach((edge) => {
    g.setEdge(edge.source, edge.target);
  });
  
  dagre.layout(g);
  
  const layoutedNodes = nodes.map((node) => {
    const dagreNode = g.node(node.id);
    return {
      ...node,
      position: {
        x: dagreNode.x - 80,   // 居中偏移 (width/2)
        y: dagreNode.y - 40,   // 居中偏移 (height/2)
      },
    };
  });
  
  set({ nodes: layoutedNodes });
};
```

### 布局方向

| 方向 | 效果 | 适用场景 |
|------|------|---------|
| LR (左→右) | 输入在左, 输出在右 | 默认, 符合阅读习惯 |
| TB (上→下) | 输入在上, 输出在下 | 管线较长时 |

---

## 节点编辑

### 选中节点

```typescript
// 点击节点 → 选中 + 更新参数面板
selectNodes: (ids: string[]) => {
  set({ selectedNodeIds: ids });
  
  // 触发参数面板更新
  if (ids.length === 1) {
    const node = get().nodes.find(n => n.id === ids[0]);
    // useOverrideStore.setActiveLevel('manual');
    // usePipelineStore 派生 → 参数面板自动更新
  }
}
```

### 删除节点

```typescript
removeNode: (id: string) => {
  const { nodes, edges } = get();
  
  // 移除关联边
  const filteredEdges = edges.filter(
    e => e.source !== id && e.target !== id
  );
  
  // 移除节点
  const filteredNodes = nodes.filter(n => n.id !== id);
  
  set({
    nodes: filteredNodes,
    edges: filteredEdges,
    selectedNodeIds: get().selectedNodeIds.filter(nid => nid !== id),
  });
}
```

### 启用/禁用节点

```typescript
toggleNodeEnabled: (id: string) => {
  set((state) => ({
    nodes: state.nodes.map((node) =>
      node.id === id
        ? { ...node, data: { ...node.data, enabled: !node.data.enabled } }
        : node
    ),
  }));
  
  // 禁用节点时, 管线重新计算
  get().markDirty();
}
```

---

## 与参数面板的联动

```mermaid
sequenceDiagram
    participant RF as ReactFlow
    participant Panel as ParameterPanel
    participant PlnStore as usePipelineStore
    participant OvrStore as useOverrideStore
    
    User->>RF: 点击 Exposure 节点
    RF->>PlnStore: selectNodes(['exposure-1'])
    PlnStore->>PlnStore: selectedNodeIds = ['exposure-1']
    
    PlnStore-->>Panel: 节点数据 (schema + params)
    Panel->>Panel: schemaToParamRows() → 渲染控件
    
    User->>Panel: 修改 EV 滑块
    Panel->>PlnStore: updateParam('exposure-1', 'ev', 1.5)
    PlnStore->>OvrStore: setOverride('exposure-1', 'ev', 1.5)
    OvrStore->>PlnStore: markDirty()
    PlnStore->>Backend: invoke('pipeline.set_params', ...)
    
    Backend-->>RF: 更新节点状态为 'computing'
    Backend-->>RF: 更新节点状态为 'ok'
```

---

## 快捷键

| 快捷键 | 操作 |
|--------|------|
| Delete / Backspace | 删除选中节点/边 |
| Ctrl+D | 复制选中节点 |
| Ctrl+A | 全选所有节点 |
| Ctrl+Z | 撤销 |
| Ctrl+Shift+Z | 重做 |
| Ctrl+L | 自动布局 |
| Ctrl+S | 保存管线到预设 |
| Ctrl+O | 从预设加载管线 |
| Tab | 焦点移至下一个节点 |
| Shift+Tab | 焦点移至上一个节点 |

---

## 空状态与错误处理

| 状态 | UI 表现 |
|------|---------|
| 空画布 (无节点) | 显示 "Add nodes by dragging plugins here" + 虚线边框 |
| 节点计算中 | StatusDot 旋转, 边流动动画 |
| 节点失败 | 红色边框 + StatusDot error + tooltip 显示错误信息 |
| 循环检测 | 尝试创建循环边时, 弹出 toast "Connection would create a cycle" |
| 孤立节点 | 无输入 → 警告图标, 无输出 → 信息图标 |

```tsx
// 空状态组件
function EmptyPipelineState() {
  return (
    <div className={styles.emptyState}>
      <FlowChartIcon size={48} />
      <h3>No nodes yet</h3>
      <p>Drag plugins from the Plugin Browser to start building your pipeline.</p>
      <p className={styles.hint}>Or use Ctrl+O to load a saved preset.</p>
    </div>
  );
}
```
