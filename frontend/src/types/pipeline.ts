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

/**
 * 后端 PersistedEdge 契约（pipeline_set_graph 反序列化要求，src/dst 形状）——
 * 与前端 React Flow 形状（PipelineEdge，source/target）并存。
 * 端口字段可缺省以兼容既有边（React Flow 边无 handle 时映射为 undefined）。
 */
export interface PersistedEdge {
  id: string;
  src: string;
  src_port?: string;
  dst: string;
  dst_port?: string;
}

/**
 * 后端 PersistedNode 契约（crates/imgcore-dag/src/persistence.rs）——
 * pipeline_set_graph/pipeline_save 入参、pipeline_get_graph/pipeline_load 出参形状。
 * op_id/params/enabled 无 serde default，缺失即反序列化失败；
 * 前端构造时以节点顶层字段为主、data（旧形态）回退。
 */
export interface PersistedNode {
  id: string;
  op_id: string;
  params: Record<string, unknown>;
  label?: string | null;
  enabled: boolean;
  position?: Position | null;
}

/**
 * 后端 PersistedGraph 契约（crates/imgcore-dag/src/persistence.rs:11-18）：
 * format_version 必填（无 serde default），无 metadata 字段——
 * getGraph/load 的响应不含名称/创建时间。
 */
export interface PersistedGraph {
  format_version: number;
  nodes: PersistedNode[];
  edges: PersistedEdge[];
}

/**
 * pipeline_set_graph/pipeline_save 入参：PersistedGraph 形状。
 * format_version 后端必填——缺失 → serde 报 missing field `format_version`，
 * 保存必失败（undo/redo/saveGraph/savePipelineAs 均先构造本形状再发送）。
 * metadata 为前端本地信息（后端 PersistedGraph 无该字段，多余字段被忽略）。
 */
export interface SetGraphInput {
  format_version: number;
  nodes: PersistedNode[];
  edges: PersistedEdge[];
  metadata?: GraphMetadata;
}

export interface GraphMetadata {
  name?: string;
  created_at: number;
  modified_at: number;
  version: number;
}

/**
 * 后端 pipeline_status 响应形状（crates/imgcore-tui/src/commands/pipeline.rs
 * PipelineStatusResponse）：state 取值为 idle|running|done|error
 * （state.rs PipelineRunState 注释），响应字段为 node_count/edge_count——
 * node_states 从不返回（审计 F11）。'computing' 保留兼容（前端 execute()
 * 本地状态机使用）；node_states 改为可选。
 */
export interface PipelineStatus {
  state: 'idle' | 'running' | 'computing' | 'done' | 'error';
  node_states?: Record<string, NodeState>;
  node_count?: number;
  edge_count?: number;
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

/**
 * 后端 log_buffer::LogEntry 契约（crates/imgcore-tui/src/log_buffer.rs:24-35，
 * serde snake_case）——pipeline_logs 返回形状，与 events.ts 的 BackendLogEntry 一致。
 * ts/code 为必填字段（前端旧契约 timestamp 恒 undefined）。
 */
export interface LogEntry {
  ts: number;
  level: 'info' | 'success' | 'warn' | 'error';
  code: string;
  message: string;
  batch_id?: string;
  file_id?: string;
  execution_id?: string;
  node_id?: string;
  duration_ms?: number;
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
