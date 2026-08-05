import { api } from './client';

export interface PresetSummary {
  id: string;
  name: string;
  description?: string;
  created_at: number;
  modified_at: number;
  node_count: number;
}

// 审计 F09/F11：Preset 类型与后端形状对齐（crates/imgcore-state/src/preset.rs）。
// 后端 Preset { id, name, graph, metadata: PresetMetadata }——顶层没有
// description/created_at/modified_at，这些字段在 metadata 内层
// （created_at/updated_at/description/icon_path）。旧前端类型把 presets_list
// 的 PresetSummary 字段错当顶层字段，与 presets_get 实际返回错配。
// presets_list 返回 PresetSummary（扁平的展示形状），保持独立类型。
export interface PresetMetadata {
  created_at: number;
  updated_at: number;
  description: string;
  icon_path?: string | null;
}

export interface Preset {
  id: string;
  name: string;
  graph: unknown; // PipelineGraph
  metadata: PresetMetadata;
}

export const presetsApi = {
  list: () => api.invoke<PresetSummary[]>('presets_list'),
  get: (presetId: string) => api.invoke<Preset>('presets_get', { presetId }),
  // 后端 presets_save 反序列化完整 Preset（metadata 后端有 serde(default)
  // 兜底，但保存旧预置时前端应构造并补齐 metadata，保证形状一致）。
  save: (preset: Preset) => api.invoke<void>('presets_save', { preset }),
};
