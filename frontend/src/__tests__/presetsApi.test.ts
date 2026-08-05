import { describe, it, expect, vi, beforeEach } from 'vitest';
import { invoke } from '@tauri-apps/api/core';
import { presetsApi } from '../api/presets';

// 审计 F09/F11：presets_api 类型与后端 Preset 形状对齐
// （crates/imgcore-state/src/preset.rs：{ id, name, graph, metadata }，
//  metadata = { created_at, updated_at, description, icon_path }）。
// 夹具形状即后端 presets_get 的真实返回；类型对齐后无需映射即可消费。

const backendPreset = {
  id: 'preset-1',
  name: '旅行调色',
  graph: { format_version: 1, nodes: [], edges: [] },
  metadata: {
    created_at: 1700000000,
    updated_at: 1700000100,
    description: '胶片风',
    icon_path: '/icons/preset-1.png',
  },
};

const backendSummary = {
  id: 'preset-1',
  name: '旅行调色',
  description: '胶片风',
  created_at: 1700000000,
  modified_at: 1700000100,
  node_count: 3,
};

describe('presetsApi', () => {
  beforeEach(() => {
    vi.clearAllMocks();
  });

  it('get 返回后端 Preset 形状（metadata 内层字段，无顶层 description/created_at）', async () => {
    vi.mocked(invoke).mockResolvedValue(backendPreset);

    const preset = await presetsApi.get('preset-1');

    expect(invoke).toHaveBeenCalledWith('presets_get', { presetId: 'preset-1' });
    // 顶层形状：id/name/graph/metadata
    expect(preset.id).toBe('preset-1');
    expect(preset.name).toBe('旅行调色');
    expect(preset.metadata).toBeDefined();
    // 描述等字段在 metadata 内层，而非顶层（旧类型错配的 description/created_at 已移除）
    expect(preset.metadata.description).toBe('胶片风');
    expect(preset.metadata.created_at).toBe(1700000000);
    expect(preset.metadata.updated_at).toBe(1700000100);
    expect(preset.metadata.icon_path).toBe('/icons/preset-1.png');
    expect((preset as unknown as Record<string, unknown>).description).toBeUndefined();
  });

  it('save 原样传递完整 Preset（含 metadata，后端反序列化形状匹配）', async () => {
    vi.mocked(invoke).mockResolvedValue(undefined);

    await presetsApi.save(backendPreset);

    expect(invoke).toHaveBeenCalledWith('presets_save', { preset: backendPreset });
  });

  it('list 返回 PresetSummary（扁平展示形状，与 Preset 区分）', async () => {
    vi.mocked(invoke).mockResolvedValue([backendSummary]);

    const list = await presetsApi.list();

    // client.ts api.invoke 对无参命令仍传 undefined 第二参
    expect(invoke).toHaveBeenCalledWith('presets_list', undefined);
    expect(list).toHaveLength(1);
    expect(list[0]).toEqual(backendSummary);
  });
});
