import type { OperatorInstance } from './operator';

export type PipelineId = string;

export interface PipelineNode {
  id: string;
  type: string; // 'operator' | 'input' | 'output' | ...
  position: { x: number; y: number };
  data: OperatorInstance;
}

export interface PipelineEdge {
  id: string;
  source: string;
  target: string;
  sourceHandle?: string;
  targetHandle?: string;
  type?: 'default' | 'smoothstep' | 'straight';
  animated?: boolean;
}

export interface Pipeline {
  id: PipelineId;
  name: string;
  nodes: PipelineNode[];
  edges: PipelineEdge[];
  createdAt: string;
  updatedAt: string;
}

export interface PipelinePreset {
  id: string;
  name: string;
  pipeline: Pipeline;
  description?: string;
  category?: string;
}
