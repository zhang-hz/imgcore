import { create } from 'zustand';
import { subscribeWithSelector } from 'zustand/middleware';
import { immer } from 'zustand/middleware/immer';
import type { PipelineNode, PipelineEdge, PipelineId } from '../types/pipeline';
import type { OperatorInstance } from '../types/operator';
import { useAppStore } from './useAppStore';

export interface PipelineState {
  nodes: PipelineNode[];
  edges: PipelineEdge[];
  selectedNodeId: string | null;
  pipelineId: PipelineId | null;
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
  setPipelineId: (id: PipelineId | null) => void;
  setPipelineName: (name: string) => void;
  pushUndo: () => void;
  undo: () => void;
  redo: () => void;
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
      nodes: [],
      edges: [],
      selectedNodeId: null,
      pipelineId: null,
      pipelineName: 'Untitled',
      undoStack: [],
      redoStack: [],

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
      setSelectedNode: (id) => set((s) => { s.selectedNodeId = id; }),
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
          s.undoStack.push({ nodes: JSON.parse(JSON.stringify(s.nodes)), edges: JSON.parse(JSON.stringify(s.edges)) });
          if (s.undoStack.length > 50) s.undoStack.shift();
          s.redoStack = [];
        }),
      undo: () => {
        const prev = _get().undoStack.at(-1);
        if (!prev) return;
        set((s) => {
          const current = { nodes: JSON.parse(JSON.stringify(s.nodes)), edges: JSON.parse(JSON.stringify(s.edges)) };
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
          const current = { nodes: JSON.parse(JSON.stringify(s.nodes)), edges: JSON.parse(JSON.stringify(s.edges)) };
          s.redoStack.pop();
          s.undoStack.push(current);
          s.nodes = next.nodes;
          s.edges = next.edges;
        });
        markDirty();
      },
    })),
  ),
);
