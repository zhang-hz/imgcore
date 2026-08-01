import { api } from './client';
import type {
  PipelineGraph, PipelineNode,
  PipelineStatus, ValidationResult, LogEntry, Position, SetGraphInput,
} from '../types/pipeline';

export const pipelineApi = {
  getGraph: (pipelineId?: string) =>
    api.invoke<PipelineGraph>('pipeline_get_graph', { pipelineId }),
  setGraph: (graph: SetGraphInput) =>
    api.invoke<string>('pipeline_set_graph', { graph }),
  save: (name: string, description: string | undefined, graph: PipelineGraph) =>
    api.invoke<string>('pipeline_save', { name, description, graph }),
  load: (presetId: string) =>
    api.invoke<PipelineGraph>('pipeline_load', { presetId }),
  addNode: (opId: string, position: Position) =>
    api.invoke<PipelineNode>('pipeline_add_node', { opId, position }),
  removeNode: (nodeId: string) =>
    api.invoke<void>('pipeline_remove_node', { nodeId }),
  connectNodes: (sourceNode: string, sourcePort: string, targetNode: string, targetPort: string) =>
    api.invoke<string>('pipeline_connect_nodes', { sourceNode, sourcePort, targetNode, targetPort }),
  disconnectNodes: (edgeId: string) =>
    api.invoke<void>('pipeline_disconnect_nodes', { edgeId }),
  renameNode: (nodeId: string, label: string) =>
    api.invoke<void>('pipeline_rename_node', { nodeId, label }),
  copyNode: (nodeId: string) =>
    api.invoke<PipelineNode>('pipeline_copy_node', { nodeId }),
  duplicateNode: (nodeId: string, offset: Position) =>
    api.invoke<PipelineNode>('pipeline_duplicate_node', { nodeId, position: offset }),
  toggleNode: (nodeId: string, enabled: boolean) =>
    api.invoke<void>('pipeline_toggle_node', { nodeId, enabled }),
  setParams: (nodeId: string, params: Record<string, unknown>) =>
    api.invoke<void>('pipeline_set_params', { nodeId, params }),
  getParams: (nodeId: string) =>
    api.invoke<Record<string, unknown>>('pipeline_get_params', { nodeId }),
  execute: () =>
    api.invoke<string>('pipeline_execute'),
  validate: (nodeId?: string) =>
    api.invoke<ValidationResult>('pipeline_validate', { nodeId }),
  status: () =>
    api.invoke<PipelineStatus>('pipeline_status'),
  logs: (maxCount?: number) =>
    api.invoke<LogEntry[]>('pipeline_logs', { maxCount }),
};
