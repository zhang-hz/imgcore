import { create } from 'zustand';
import { subscribeWithSelector } from 'zustand/middleware';
import { immer } from 'zustand/middleware/immer';
import type { PipelineNode, PipelineEdge, PipelineStatus, ValidationResult, LogEntry, Position } from '../types/pipeline';
import type { OperatorInstance } from '../types/operator';
import { pipelineApi } from '../api/pipeline';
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
  undo: () => void;
  redo: () => void;

  // --- V2 properties (API-backed) ---
  selectedEdgeId: string | null;
  pipelineState: 'idle' | 'computing' | 'done' | 'error';
  executionProgress: number | null;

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
  onPreviewUpdated: (payload: { status: string; image_url?: string }) => void;

  pipelineCreatedAt?: number;
}

function markDirty(): void {
  useAppStore.getState().setIsDirty(true);
}

function markClean(): void {
  useAppStore.getState().setIsDirty(false);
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

      // --- V1 methods ---
      setNodes: (nodes) => { set((s) => { s.nodes = nodes; }); markDirty(); },
      setEdges: (edges) => { set((s) => { s.edges = edges; }); markDirty(); },
      addNode: (op) => {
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
        set((s) => {
          s.nodes = s.nodes.filter((n) => n.id !== id);
          s.edges = s.edges.filter((e) => e.source !== id && e.target !== id);
          if (s.selectedNodeId === id) s.selectedNodeId = null;
        });
        markDirty();
      },
      updateNodeParams: (nodeId, params) => {
        set((s) => {
          const node = s.nodes.find((n) => n.id === nodeId);
          if (node) {
            node.data.params = { ...node.data.params, ...params };
          }
        });
        markDirty();
      },
      setSelectedNode: (id) => set((s) => { s.selectedNodeId = id; s.selectedEdgeId = null; }),
      clearPipeline: () => {
        set((s) => {
          s.nodes = [];
          s.edges = [];
          s.selectedNodeId = null;
        });
        markClean();
      },
      setPipelineId: (id) => set((s) => { s.pipelineId = id; }),
      setPipelineName: (name) => { set((s) => { s.pipelineName = name; }); markDirty(); },
      pushUndo: () =>
        set((s) => {
          s.undoStack.push({ nodes: structuredClone(_get().nodes), edges: structuredClone(_get().edges) });
          if (s.undoStack.length > 50) s.undoStack.shift();
          s.redoStack = [];
        }),
      undo: () => {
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
      },
      redo: () => {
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
      },

      // --- V2 state ---
      selectedEdgeId: null,
      pipelineState: 'idle',
      executionProgress: null,
      pipelineCreatedAt: undefined as number | undefined,

      // --- V2 API-backed actions ---
      loadGraph: async () => {
        try {
          const graph = await pipelineApi.getGraph();
          set((s) => {
            s.nodes = graph.nodes;
            s.edges = graph.edges;
            if (graph.metadata?.name) s.pipelineName = graph.metadata.name;
            if (graph.metadata?.created_at) s.pipelineCreatedAt = graph.metadata.created_at;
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
          const graph = {
            nodes: current.nodes,
            edges: current.edges,
            metadata: {
              name: current.pipelineName,
              created_at: existingCreatedAt,
              modified_at: Date.now(),
              version: 1,
            },
          };
          await pipelineApi.setGraph(graph);
          set({ pipelineCreatedAt: existingCreatedAt });
          markClean();
        } catch (e) {
          console.error('Failed to save graph:', e);
          throw e;
        }
      },

      savePipelineAs: async (name) => {
        const graph = {
          nodes: _get().nodes,
          edges: _get().edges,
          metadata: { name, created_at: Date.now(), modified_at: Date.now(), version: 1 },
        };
        await pipelineApi.save(name, undefined, graph);
      },

      loadPipeline: async (presetId) => {
        const graph = await pipelineApi.load(presetId);
        set((s) => {
          s.nodes = graph.nodes;
          s.edges = graph.edges;
          s.pipelineName = graph.metadata?.name ?? 'Untitled';
        });
      },

      addOpNode: async (opId, pos) => {
        const node = await pipelineApi.addNode(opId, pos);
        set((s) => { s.nodes.push(node); });
        markDirty();
      },

      renameNodeV2: async (id, label) => {
        await pipelineApi.renameNode(id, label);
        set((s) => {
          const node = s.nodes.find((n) => n.id === id);
          if (node) {
            node.label = label;
            if (node.data) node.data.label = label;
          }
        });
        markDirty();
      },

      copyNode: async (id) => {
        try {
          return await pipelineApi.copyNode(id);
        } catch {
          return null;
        }
      },

      duplicateNode: async (id, offset) => {
        const newNode = await pipelineApi.duplicateNode(id, offset);
        set((s) => { s.nodes.push(newNode); });
        markDirty();
      },

      toggleNode: async (id, enabled) => {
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
      },

      connectNodes: async (src, sPort, tgt, tPort) => {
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
      },

      disconnectNodes: async (edgeId) => {
        await pipelineApi.disconnectNodes(edgeId);
        set((s) => { s.edges = s.edges.filter((e) => e.id !== edgeId); });
        markDirty();
      },

      setNodeParams: async (nodeId, params) => {
        await pipelineApi.setParams(nodeId, params);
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
      },

      getNodeParams: async (nodeId) => {
        return await pipelineApi.getParams(nodeId);
      },

      execute: async () => {
        set((s) => { s.pipelineState = 'computing'; });
        try {
          await pipelineApi.execute();
          set((s) => { s.pipelineState = 'done'; });
        } catch (e) {
          set((s) => { s.pipelineState = 'error'; });
          throw e;
        }
      },

      validate: async (nodeId?) => {
        return await pipelineApi.validate(nodeId);
      },

      getStatus: async () => {
        return await pipelineApi.status();
      },

      getLogs: async (maxCount?) => {
        return await pipelineApi.logs(maxCount);
      },

      // --- V2 pure frontend actions ---
      selectNode: (id) => set((s) => { s.selectedNodeId = id; s.selectedEdgeId = null; }),
      selectEdge: (id) => set((s) => { s.selectedEdgeId = id; s.selectedNodeId = null; }),
      moveNode: (id, pos) => {
        set((s) => {
          const node = s.nodes.find((n) => n.id === id);
          if (node) node.position = pos;
        });
      },

      // --- V2 event handlers ---
      onPreviewUpdated: (payload) => {
        if (payload.status === 'recomputing') {
          set((s) => { s.pipelineState = 'computing'; });
        } else if (payload.status === 'ok') {
          set((s) => { s.pipelineState = 'done'; });
        } else if (payload.status === 'error') {
          set((s) => { s.pipelineState = 'error'; });
        }
      },
    })),
  ),
);
