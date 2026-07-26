import { api } from './client';

export interface PresetSummary {
  id: string;
  name: string;
  description?: string;
  created_at: number;
  modified_at: number;
  node_count: number;
}

export interface Preset {
  id: string;
  name: string;
  description?: string;
  graph: unknown; // PipelineGraph
  created_at: number;
  modified_at: number;
}

export const presetsApi = {
  list: () => api.invoke<PresetSummary[]>('presets.list'),
  get: (presetId: string) => api.invoke<Preset>('presets.get', { presetId }),
  save: (preset: Partial<Preset>) => api.invoke<void>('presets.save', { preset }),
};
