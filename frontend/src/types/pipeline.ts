import type { OperatorInstance } from './operator';

export type PipelineId = string | null;

export interface PipelineNode {
  id: string;
  type: string; // 'operator' | 'input' | 'output' | ...
  position: { x: number; y: number };
  data: OperatorInstance;
  // New v2 API fields
  op_id?: string;           // "builtin:exposure"
  label?: string;
  enabled?: boolean;
  params?: Record<string, unknown>;
  state?: NodeState;
}

export interface PipelineEdge {
  id: string;
  source: string;
  target: string;
  sourceHandle?: string;
  targetHandle?: string;
  type?: 'default' | 'smoothstep' | 'straight';
  animated?: boolean;
  // New v2 API fields
  source_node?: string;
  source_port?: string;
  target_node?: string;
  target_port?: string;
}

export interface Position {
  x: number;
  y: number;
}

export type NodeState =
  | { status: 'idle' }
  | { status: 'computing'; progress?: number }
  | { status: 'done' }
  | { status: 'error'; message: string };

export interface PipelineGraph {
  nodes: PipelineNode[];
  edges: PipelineEdge[];
  metadata: GraphMetadata;
}

export interface GraphMetadata {
  name?: string;
  created_at: number;
  modified_at: number;
  version: number;
}

export interface PipelineStatus {
  state: 'idle' | 'computing' | 'done' | 'error';
  node_states: Record<string, NodeState>;
  progress?: number;
  execution_time_ms?: number;
  error_summary?: string;
}

export interface ValidationResult {
  valid: boolean;
  issues: ValidationIssue[];
}

export interface ValidationIssue {
  severity: 'error' | 'warning' | 'info';
  node_id?: string;
  message: string;
  code: string;
}

export interface LogEntry {
  timestamp: number;
  level: string;
  node_id?: string;
  message: string;
}

// Existing types kept for backward compatibility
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
