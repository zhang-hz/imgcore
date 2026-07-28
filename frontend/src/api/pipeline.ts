import { api } from './client';
import type {
  PipelineGraph, PipelineNode,
  PipelineStatus, ValidationResult, LogEntry, Position,
} from '../types/pipeline';

export const pipelineApi = {
  getGraph: (pipelineId?: string) =>
    api.invoke<PipelineGraph>('pipeline.get_graph', { pipelineId }),
  setGraph: (graph: PipelineGraph) =>
    api.invoke<string>('pipeline.set_graph', { graph }),
  save: (name: string, description: string | undefined, graph: PipelineGraph) =>
    api.invoke<string>('pipeline.save', { name, description, graph }),
  load: (presetId: string) =>
    api.invoke<PipelineGraph>('pipeline.load', { presetId }),
  addNode: (opId: string, position: Position) =>
    api.invoke<PipelineNode>('pipeline.add_node', { opId, position }),
  removeNode: (nodeId: string) =>
    api.invoke<void>('pipeline.remove_node', { nodeId }),
  connectNodes: (sourceNode: string, sourcePort: string, targetNode: string, targetPort: string) =>
    api.invoke<string>('pipeline.connect_nodes', { sourceNode, sourcePort, targetNode, targetPort }),
  disconnectNodes: (edgeId: string) =>
    api.invoke<void>('pipeline.disconnect_nodes', { edgeId }),
  renameNode: (nodeId: string, label: string) =>
    api.invoke<void>('pipeline.rename_node', { nodeId, label }),
  copyNode: (nodeId: string) =>
    api.invoke<PipelineNode>('pipeline.copy_node', { nodeId }),
  duplicateNode: (nodeId: string, offset: Position) =>
    api.invoke<PipelineNode>('pipeline.duplicate_node', { nodeId, position: offset }),
  toggleNode: (nodeId: string, enabled: boolean) =>
    api.invoke<void>('pipeline.toggle_node', { nodeId, enabled }),
  setParams: (nodeId: string, params: Record<string, unknown>) =>
    api.invoke<void>('pipeline.set_params', { nodeId, params }),
  getParams: (nodeId: string) =>
    api.invoke<Record<string, unknown>>('pipeline.get_params', { nodeId }),
  execute: () =>
    api.invoke<string>('pipeline.execute'),
  validate: (nodeId?: string) =>
    api.invoke<ValidationResult>('pipeline.validate', { nodeId }),
  status: () =>
    api.invoke<PipelineStatus>('pipeline.status'),
  logs: (maxCount?: number) =>
    api.invoke<LogEntry[]>('pipeline.logs', { maxCount }),
};
