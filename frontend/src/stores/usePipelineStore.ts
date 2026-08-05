import { create } from 'zustand';
import { subscribeWithSelector } from 'zustand/middleware';
import { immer } from 'zustand/middleware/immer';
import type {
  PipelineNode, PipelineEdge, PipelineStatus, ValidationResult, LogEntry, Position,
  PersistedNode, PersistedEdge, SetGraphInput, GraphMetadata,
} from '../types/pipeline';
import type { OperatorInstance } from '../types/operator';
import { pipelineApi } from '../api/pipeline';
import { previewApi } from '../api/preview';
import { useAppStore } from './useAppStore';

export interface PipelineState {
  // --- V1 properties (kept for backward compatibility) ---
  nodes: PipelineNode[];
  edges: PipelineEdge[];
  selectedNodeId: string | null;
  pipelineId: string | null;
  pipelineName: string;
  undoStack: Array<{ nodes: PipelineNode[]; edges: PipelineEdge[] }>;
  redoStack: Array<{ nodes: PipelineNode[]; edges: PipelineEdge[] }>;
  clipboard: Record<string, unknown> | null;

  setNodes: (nodes: PipelineNode[]) => void;
  setEdges: (edges: PipelineEdge[]) => void;
  addNode: (op: OperatorInstance) => string;
  removeNode: (id: string) => void;
  updateNodeParams: (nodeId: string, params: Record<string, unknown>) => void;
  setSelectedNode: (id: string | null) => void;
  clearPipeline: () => void;
  setPipelineId: (id: string | null) => void;
  setPipelineName: (name: string) => void;
  pushUndo: () => void;
  undo: () => Promise<void>;
  redo: () => Promise<void>;

  // --- V2 properties (API-backed) ---
  selectedEdgeId: string | null;
  pipelineState: 'idle' | 'computing' | 'done' | 'error';
  executionProgress: number | null;
  previewImageUrl: string | null;
  // F02：previewImageUrl 关联的文件 id（后端 preview_updated 的 image_id）——
  // 与 activeFileId 不匹配的渲染结果不应用，切换文件后不显示旧文件渲染图
  previewFileId: string | null;

  // V2 actions — API-backed
  loadGraph: () => Promise<void>;
  saveGraph: () => Promise<void>;
  savePipelineAs: (name: string) => Promise<void>;
  loadPipeline: (presetId: string) => Promise<void>;
  addOpNode: (opId: string, pos: Position) => Promise<void>;
  renameNodeV2: (id: string, label: string) => Promise<void>;
  copyNode: (id: string) => Promise<PipelineNode | null>;
  duplicateNode: (id: string, offset: Position) => Promise<void>;
  toggleNode: (id: string, enabled?: boolean) => Promise<void>;
  connectNodes: (src: string, sPort: string, tgt: string, tPort: string) => Promise<void>;
  disconnectNodes: (edgeId: string) => Promise<void>;
  setNodeParams: (nodeId: string, params: Record<string, unknown>) => Promise<void>;
  getNodeParams: (nodeId: string) => Promise<Record<string, unknown>>;
  execute: () => Promise<void>;
  validate: (nodeId?: string) => Promise<ValidationResult>;
  getStatus: () => Promise<PipelineStatus>;
  getLogs: (maxCount?: number) => Promise<LogEntry[]>;

  // V2 actions — pure frontend
  selectNode: (id: string | null) => void;
  selectEdge: (id: string | null) => void;
  moveNode: (id: string, pos: Position) => void;

  // V2 event handlers
  onPreviewUpdated: (payload: { status: string; image_url?: string; image_id?: string }) => void;
  // 清空预览缓存（文件切换时由 useAppStore.selectFile 调用；F02）
  clearPreview: () => void;

  pipelineCreatedAt?: number;
}

function markDirty(): void {
  useAppStore.getState().setIsDirty(true);
}

function markClean(): void {
  useAppStore.getState().setIsDirty(false);
}

/**
 * 构造 PersistedGraph 形状（与 crates/imgcore-dag/src/persistence.rs 契约一致）：
 * format_version 必填（serde 无默认值，缺失 → pipeline_set_graph 反序列化失败）；
 * 节点取顶层 op_id/params/label/enabled/position（data 仅作旧形态回退）；
 * 边把 React Flow 形状（source/target）映射为 PersistedEdge（src/dst）——
 * 原样发送会报 missing field `src`（E2E 03 实测）。
 * undo/redo/saveGraph/savePipelineAs 共用，保证所有保存路径同一形状（F06/F11）。
 */
function toPersistedGraph(
  nodes: PipelineNode[],
  edges: PipelineEdge[],
  metadata?: GraphMetadata,
): SetGraphInput {
  return {
    format_version: 1,
    nodes: nodes.map((n) => ({
      id: n.id,
      op_id: n.op_id ?? n.data?.opId ?? '',
      params: n.params ?? n.data?.params ?? {},
      label: n.label ?? n.data?.label ?? null,
      enabled: n.enabled ?? n.data?.enabled ?? true,
      position: n.position ?? (n.data ? { x: n.data.x ?? 0, y: n.data.y ?? 0 } : null),
    })),
    edges: edges.map((e) => ({
      id: e.id,
      src: e.source_node ?? e.source,
      src_port: e.source_port ?? e.sourceHandle,
      dst: e.target_node ?? e.target,
      dst_port: e.target_port ?? e.targetHandle,
    })),
    ...(metadata ? { metadata } : {}),
  };
}

/** PersistedNode → 前端 PipelineNode：补 React Flow 必需 type/data（F11 契约修复） */
function toPipelineNode(n: PersistedNode): PipelineNode {
  return {
    id: n.id,
    type: 'operator',
    position: n.position ?? { x: 0, y: 0 },
    data: {
      id: n.id,
      opId: n.op_id,
      x: n.position?.x ?? 0,
      y: n.position?.y ?? 0,
      params: n.params ?? {},
      enabled: n.enabled,
      label: n.label ?? undefined,
    },
    op_id: n.op_id,
    label: n.label ?? undefined,
    enabled: n.enabled,
    params: n.params ?? {},
  };
}

/** PersistedEdge → 前端 PipelineEdge（React Flow 形状，src/dst 双写保留） */
function toPipelineEdge(e: PersistedEdge): PipelineEdge {
  return {
    id: e.id,
    source: e.src,
    target: e.dst,
    sourceHandle: e.src_port,
    targetHandle: e.dst_port,
    source_node: e.src,
    source_port: e.src_port,
    target_node: e.dst,
    target_port: e.dst_port,
  };
}

// F02：防抖改为逐节点队列——每 nodeId 独立 pending 槽 + 独立定时器，
// flush 时全部待发送项都发送。旧实现单槽覆盖（pendingParams 存单条、
// 定时器只发最后一条）：跨节点连续变更时前一次参数变更永不同步后端。
const setParamsDebounceTimers = new Map<string, ReturnType<typeof setTimeout>>();
const pendingParamsMap = new Map<string, Record<string, unknown>>();

/** Helper to trigger a preview request for the active file（audit high#3/4/5：
 *  不传 pipelineId——后端 pipeline_id=None 走 active_pipeline 渲染，
 *  默认工作流与 preset 流程统一此语义，参数修改必反映到预览） */
async function triggerPreview(fileId: string, pipelineId?: string): Promise<void> {
  try {
    await previewApi.request(fileId, pipelineId);
    usePipelineStore.getState().onPreviewUpdated({ status: 'recomputing' });
  } catch {
    usePipelineStore.getState().onPreviewUpdated({ status: 'error' });
  }
}

export const usePipelineStore = create<PipelineState>()(
  subscribeWithSelector(
    immer((set, _get) => ({
      // --- V1 state ---
      nodes: [],
      edges: [],
      selectedNodeId: null,
      pipelineId: null,
      pipelineName: 'Untitled',
      undoStack: [],
      redoStack: [],
      clipboard: null,

      // --- V1 methods ---
      setNodes: (nodes) => { set((s) => { s.nodes = nodes; }); markDirty(); },
      setEdges: (edges) => { set((s) => { s.edges = edges; }); markDirty(); },
      addNode: (op) => {
        _get().pushUndo();
        const id = `node_${Date.now()}_${Math.random().toString(36).slice(2, 8)}`;
        const node: PipelineNode = {
          id,
          type: 'operator',
          position: { x: op.x ?? 0, y: op.y ?? 0 },
          data: { ...op, id },
        };
        set((s) => { s.nodes.push(node); });
        markDirty();
        return id;
      },
      removeNode: (id) => {
        _get().pushUndo();
        set((s) => {
          s.nodes = s.nodes.filter((n) => n.id !== id);
          s.edges = s.edges.filter((e) => e.source !== id && e.target !== id);
          if (s.selectedNodeId === id) s.selectedNodeId = null;
        });
        markDirty();
      },
      updateNodeParams: (nodeId, params) => {
        _get().pushUndo();
        set((s) => {
          const node = s.nodes.find((n) => n.id === nodeId);
          if (node) {
            // 后端 PersistedNode 无 data 字段（与 PipelineEditor/ParameterPanel 同契约修复）：
            // 顶层 params 为主，data 仅作旧形态回退
            if (node.data) {
              node.data.params = { ...node.data.params, ...params };
            } else {
              node.params = { ...(node.params ?? {}), ...params };
            }
          }
        });
        markDirty();
      },
      setSelectedNode: (id) => set((s) => { s.selectedNodeId = id; s.selectedEdgeId = null; }),
      clearPipeline: () => {
        _get().pushUndo();
        set((s) => {
          s.nodes = [];
          s.edges = [];
          s.selectedNodeId = null;
        });
        markClean();
      },
      setPipelineId: (id) => set((s) => { s.pipelineId = id; }),
      setPipelineName: (name) => { set((s) => { s.pipelineName = name; }); markDirty(); },
      // B5 修复：pushUndo 现由各 mutating action 在变更前调用（此前无任何调用点，
      // undo/redo 栈永远为空）。去重守卫：与栈顶快照相同（同一次变更触发的
      // 多个 action，如 updateNodeParams + setNodeParams 双写）则不重复入栈。
      pushUndo: () =>
        set((s) => {
          const snapshot = { nodes: structuredClone(_get().nodes), edges: structuredClone(_get().edges) };
          const last = s.undoStack.at(-1);
          if (last && JSON.stringify(last) === JSON.stringify(snapshot)) return;
          s.undoStack.push(snapshot);
          if (s.undoStack.length > 50) s.undoStack.shift();
          s.redoStack = [];
        }),
      undo: async () => {
        const prev = _get().undoStack.at(-1);
        if (!prev) return;
        set((s) => {
          const current = { nodes: structuredClone(_get().nodes), edges: structuredClone(_get().edges) };
          s.undoStack.pop();
          s.redoStack.push(current);
          s.nodes = prev.nodes;
          s.edges = prev.edges;
        });
        markDirty();
        try {
          const current = _get();
          await pipelineApi.setGraph(toPersistedGraph(current.nodes, current.edges, {
            created_at: current.pipelineCreatedAt ?? Date.now(),
            modified_at: Date.now(),
            version: 1,
          }));
        } catch {
          // ApiClient handles toast
        }
      },
      redo: async () => {
        const next = _get().redoStack.at(-1);
        if (!next) return;
        set((s) => {
          const current = { nodes: structuredClone(_get().nodes), edges: structuredClone(_get().edges) };
          s.redoStack.pop();
          s.undoStack.push(current);
          s.nodes = next.nodes;
          s.edges = next.edges;
        });
        markDirty();
        try {
          const current = _get();
          await pipelineApi.setGraph(toPersistedGraph(current.nodes, current.edges, {
            created_at: current.pipelineCreatedAt ?? Date.now(),
            modified_at: Date.now(),
            version: 1,
          }));
        } catch {
          // ApiClient handles toast
        }
      },

      // --- V2 state ---
      selectedEdgeId: null,
      pipelineState: 'idle',
      executionProgress: null,
      previewImageUrl: null,
      previewFileId: null,
      pipelineCreatedAt: undefined as number | undefined,

      // --- V2 API-backed actions ---
      loadGraph: async () => {
        try {
          const graph = await pipelineApi.getGraph();
          set((s) => {
            // F11 契约修复：后端返回 PersistedGraph（无 metadata 字段），
            // 名称/创建时间无法从图恢复——保持当前值不再恒置 Untitled；
            // 节点/边转换为前端 React Flow 形状（补 type/data 必需字段）
            s.nodes = graph.nodes.map(toPipelineNode);
            s.edges = graph.edges.map(toPipelineEdge);
          });
          markClean();
        } catch {
          console.warn('No saved pipeline found, starting fresh');
        }
      },

      saveGraph: async () => {
        try {
          const current = _get();
          const existingCreatedAt = current.pipelineCreatedAt ?? Date.now();
          // F06/F11：保存前构造 PersistedGraph 形状（format_version 必填、
          // 边 src/dst 映射）——与 undo/redo 同一契约，缺 format_version/src
          // 必致 pipeline_set_graph 反序列化失败
          const graph = toPersistedGraph(current.nodes, current.edges, {
            name: current.pipelineName,
            created_at: existingCreatedAt,
            modified_at: Date.now(),
            version: 1,
          });
          await pipelineApi.setGraph(graph);
          set({ pipelineCreatedAt: existingCreatedAt });
          markClean();
        } catch (e) {
          console.error('Failed to save graph:', e);
          throw e;
        }
      },

      savePipelineAs: async (name) => {
        try {
          const graph = toPersistedGraph(_get().nodes, _get().edges, {
            name,
            created_at: Date.now(),
            modified_at: Date.now(),
            version: 1,
          });
          await pipelineApi.save(name, undefined, graph);
        } catch (e) {
          console.error('savePipelineAs failed:', e);
          throw e;
        }
      },

      loadPipeline: async (presetId) => {
        try {
          const graph = await pipelineApi.load(presetId);
          set((s) => {
            // 后端 PersistedGraph 无 metadata：pipelineName 保持当前值
            s.nodes = graph.nodes.map(toPipelineNode);
            s.edges = graph.edges.map(toPipelineEdge);
            // T4b：记录当前 preset id——startBatchV2 的 preset_id 来源
            // （无 preset 时为空串 → 后端 nil-UUID → active_pipeline 派生）
            s.pipelineId = presetId;
          });
        } catch (e) {
          console.error('loadPipeline failed:', e);
          throw e;
        }
      },

      addOpNode: async (opId, pos) => {
        _get().pushUndo();
        try {
          const node = await pipelineApi.addNode(opId, pos);
          set((s) => { s.nodes.push(node); });
          markDirty();
        } catch (e) {
          console.error('addOpNode failed:', e);
          throw e;
        }
      },

      renameNodeV2: async (id, label) => {
        _get().pushUndo();
        try {
          await pipelineApi.renameNode(id, label);
          set((s) => {
            const node = s.nodes.find((n) => n.id === id);
            if (node) {
              node.label = label;
              if (node.data) node.data.label = label;
            }
          });
          markDirty();
        } catch (e) {
          console.error('renameNodeV2 failed:', e);
          throw e;
        }
      },

      copyNode: async (id) => {
        try {
          const result = await pipelineApi.copyNode(id);
          set((s) => { s.clipboard = result as unknown as Record<string, unknown> | null; });
          return result;
        } catch {
          return null;
        }
      },

      duplicateNode: async (id, offset) => {
        _get().pushUndo();
        try {
          const newNode = await pipelineApi.duplicateNode(id, offset);
          set((s) => { s.nodes.push(newNode); });
          markDirty();
        } catch (e) {
          console.error('duplicateNode failed:', e);
          throw e;
        }
      },

      toggleNode: async (id, enabled) => {
        _get().pushUndo();
        try {
          const newEnabled = enabled ?? !_get().nodes.find((n) => n.id === id)?.enabled;
          await pipelineApi.toggleNode(id, newEnabled ?? false);
          set((s) => {
            const node = s.nodes.find((n) => n.id === id);
            if (node) {
              node.enabled = newEnabled;
              if (node.data) node.data.enabled = newEnabled;
            }
          });
          markDirty();
        } catch (e) {
          console.error('toggleNode failed:', e);
          throw e;
        }
      },

      connectNodes: async (src, sPort, tgt, tPort) => {
        _get().pushUndo();
        try {
          const edgeId = await pipelineApi.connectNodes(src, sPort, tgt, tPort);
          set((s) => {
            s.edges.push({
              id: edgeId,
              source: src,
              target: tgt,
              sourceHandle: sPort,
              targetHandle: tPort,
              source_node: src,
              source_port: sPort,
              target_node: tgt,
              target_port: tPort,
            });
          });
          markDirty();
        } catch (e) {
          console.error('connectNodes failed:', e);
          throw e;
        }
      },

      disconnectNodes: async (edgeId) => {
        _get().pushUndo();
        try {
          await pipelineApi.disconnectNodes(edgeId);
          set((s) => { s.edges = s.edges.filter((e) => e.id !== edgeId); });
          markDirty();
        } catch (e) {
          console.error('disconnectNodes failed:', e);
          throw e;
        }
      },

      setNodeParams: async (nodeId, params) => {
        // 不在此 pushUndo：ParameterPanel 每次参数变更总是先调 updateNodeParams
        // （其内已 push），此处再 push 会造成每个 tick 双快照。
        // 1. Update local state immediately (UI responsiveness)
        set((s) => {
          const node = s.nodes.find((n) => n.id === nodeId);
          if (node) {
            if (node.params) {
              node.params = { ...node.params, ...params };
            } else {
              node.params = { ...params };
            }
            if (node.data) node.data.params = { ...node.data.params, ...params };
          }
        });
        markDirty();

        // 2. Debounce the API sync + preview trigger (50ms)——逐节点队列：
        // 同一节点 50ms 内的连续变更合并为一次 API 调用（合并进该节点
        // 的 pending 槽），跨节点变更互不覆盖（各节点独立槽 + 独立定时器，
        // flush 时全部发送）
        pendingParamsMap.set(nodeId, { ...(pendingParamsMap.get(nodeId) ?? {}), ...params });
        const existing = setParamsDebounceTimers.get(nodeId);
        if (existing) clearTimeout(existing);
        setParamsDebounceTimers.set(nodeId, setTimeout(async () => {
          setParamsDebounceTimers.delete(nodeId);
          const merged = pendingParamsMap.get(nodeId);
          pendingParamsMap.delete(nodeId);
          if (!merged) return;
          try {
            await pipelineApi.setParams(nodeId, merged);
            // fileId 取 flush 时刻的活动文件（旧实现捕获调用时刻的
            // activeFileId，防抖窗口内切换文件后预览请求发给旧文件）
            const fileId = useAppStore.getState().activeFileId;
            if (fileId) {
              triggerPreview(fileId);
            }
          } catch (e) {
            set((s) => { s.pipelineState = 'error'; });
            console.error('setNodeParams API failed:', e);
          }
        }, 50));
      },

      getNodeParams: async (nodeId) => {
        try {
          return await pipelineApi.getParams(nodeId);
        } catch (e) {
          console.error('getNodeParams failed:', e);
          throw e;
        }
      },

      execute: async () => {
        set((s) => { s.pipelineState = 'computing'; });
        try {
          // F11：pipeline_execute 提交即返回 { execution_id }，实际渲染在
          // 后端后台任务中——提交后保持 'computing'（旧实现 await 后立即置
          // done，此时后端仍在渲染，状态与实际不符）；完成态由后端事件
          // （preview_updated ok/error）驱动（P0-E 完成回调校验 execution_id
          // 后 emit，前端相应接线）
          await pipelineApi.execute();
        } catch (e) {
          set((s) => { s.pipelineState = 'error'; });
          throw e;
        }
      },

      validate: async (nodeId?) => {
        try {
          return await pipelineApi.validate(nodeId);
        } catch (e) {
          console.error('validate failed:', e);
          throw e;
        }
      },

      getStatus: async () => {
        try {
          return await pipelineApi.status();
        } catch (e) {
          console.error('getStatus failed:', e);
          throw e;
        }
      },

      getLogs: async (maxCount?) => {
        try {
          return await pipelineApi.logs(maxCount);
        } catch (e) {
          console.error('getLogs failed:', e);
          throw e;
        }
      },

      // --- V2 pure frontend actions ---
      selectNode: (id) => set((s) => { s.selectedNodeId = id; s.selectedEdgeId = null; }),
      selectEdge: (id) => set((s) => { s.selectedEdgeId = id; s.selectedNodeId = null; }),
      moveNode: (id, pos) => {
        // F02：与 addNode/removeNode/updateNodeParams 一致——先入 undo 栈
        // （PipelineEditor 每次拖拽结束调用一次）再 markDirty
        _get().pushUndo();
        set((s) => {
          const node = s.nodes.find((n) => n.id === id);
          if (node) node.position = pos;
        });
        markDirty();
      },

      // --- V2 event handlers ---
      onPreviewUpdated: (payload) => {
        if (payload.status === 'recomputing') {
          set((s) => {
            s.pipelineState = 'computing';
            if (payload.image_id) s.previewFileId = payload.image_id;
          });
        } else if (payload.status === 'ok') {
          set((s) => {
            s.pipelineState = 'done';
            // F02：后端 preview_updated 的 image_id 即渲染的文件 id——
            // 与当前活动文件不匹配的渲染结果不应用（切换文件后不显示
            // 旧文件渲染图）；无 image_id（本地合成/旧事件）保持兼容直接应用
            if (!payload.image_id || payload.image_id === useAppStore.getState().activeFileId) {
              s.previewFileId = payload.image_id ?? s.previewFileId;
              if (payload.image_url) s.previewImageUrl = payload.image_url;
            }
          });
        } else if (payload.status === 'error') {
          set((s) => { s.pipelineState = 'error'; });
        }
      },

      clearPreview: () => set((s) => { s.previewImageUrl = null; s.previewFileId = null; }),
    })),
  ),
);
