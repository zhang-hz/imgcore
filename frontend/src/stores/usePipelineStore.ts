import { create } from 'zustand';
import { subscribeWithSelector } from 'zustand/middleware';
import { immer } from 'zustand/middleware/immer';
import type { PipelineNode, PipelineEdge, PipelineId } from '../types/pipeline';
import type { OperatorInstance } from '../types/operator';

export interface PipelineState {
  nodes: PipelineNode[];
  edges: PipelineEdge[];
  selectedNodeId: string | null;
  pipelineId: PipelineId | null;
  pipelineName: string;
  isDirty: boolean;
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

export const usePipelineStore = create<PipelineState>()(
  subscribeWithSelector(
    immer((set, _get) => ({
      nodes: [],
      edges: [],
      selectedNodeId: null,
      pipelineId: null,
      pipelineName: 'Untitled',
      isDirty: false,
      undoStack: [],
      redoStack: [],

      setNodes: (nodes) => set((s) => { s.nodes = nodes; s.isDirty = true; }),
      setEdges: (edges) => set((s) => { s.edges = edges; s.isDirty = true; }),
      addNode: (op) => {
        const id = `node_${Date.now()}_${Math.random().toString(36).slice(2, 8)}`;
        const node: PipelineNode = {
          id,
          type: 'operator',
          position: { x: op.x ?? 0, y: op.y ?? 0 },
          data: { ...op, id },
        };
        set((s) => { s.nodes.push(node); s.isDirty = true; });
        return id;
      },
      removeNode: (id) =>
        set((s) => {
          s.nodes = s.nodes.filter((n) => n.id !== id);
          s.edges = s.edges.filter((e) => e.source !== id && e.target !== id);
          if (s.selectedNodeId === id) s.selectedNodeId = null;
          s.isDirty = true;
        }),
      updateNodeParams: (nodeId, params) =>
        set((s) => {
          const node = s.nodes.find((n) => n.id === nodeId);
          if (node) {
            node.data.params = { ...node.data.params, ...params };
            s.isDirty = true;
          }
        }),
      setSelectedNode: (id) => set((s) => { s.selectedNodeId = id; }),
      clearPipeline: () =>
        set((s) => {
          s.nodes = [];
          s.edges = [];
          s.selectedNodeId = null;
          s.isDirty = false;
        }),
      setPipelineId: (id) => set((s) => { s.pipelineId = id; }),
      setPipelineName: (name) => set((s) => { s.pipelineName = name; s.isDirty = true; }),
      pushUndo: () =>
        set((s) => {
          s.undoStack.push({ nodes: JSON.parse(JSON.stringify(s.nodes)), edges: JSON.parse(JSON.stringify(s.edges)) });
          if (s.undoStack.length > 50) s.undoStack.shift();
          s.redoStack = [];
        }),
      undo: () =>
        set((s) => {
          const current = { nodes: JSON.parse(JSON.stringify(s.nodes)), edges: JSON.parse(JSON.stringify(s.edges)) };
          const prev = s.undoStack.pop();
          if (prev) {
            s.redoStack.push(current);
            s.nodes = prev.nodes;
            s.edges = prev.edges;
            s.isDirty = true;
          }
        }),
      redo: () =>
        set((s) => {
          const current = { nodes: JSON.parse(JSON.stringify(s.nodes)), edges: JSON.parse(JSON.stringify(s.edges)) };
          const next = s.redoStack.pop();
          if (next) {
            s.undoStack.push(current);
            s.nodes = next.nodes;
            s.edges = next.edges;
            s.isDirty = true;
          }
        }),
    })),
  ),
);
