import { describe, it, expect, vi, beforeEach } from 'vitest';
import { invoke } from '@tauri-apps/api/core';
import { api } from '../api/client';
import { previewApi } from '../api/preview';
import { batchApi } from '../api/batch';

describe('api', () => {
  beforeEach(() => {
    vi.clearAllMocks();
  });

  it('dispatches imgcore:api-error event on failure', async () => {
    vi.mocked(invoke).mockRejectedValue(new Error('API error'));

    const listener = vi.fn();
    window.addEventListener('imgcore:api-error', listener);

    await expect(api.invoke('test_cmd')).rejects.toThrow();
    expect(listener).toHaveBeenCalled();

    window.removeEventListener('imgcore:api-error', listener);
  });

  it('parses ApiError JSON from Tauri invoke rejection', async () => {
    vi.mocked(invoke).mockRejectedValue(
      new Error('Error invoking RPC: files_list: {"code":"state_error","message":"failed to load state","details":{}}')
    );

    const listener = vi.fn();
    window.addEventListener('imgcore:api-error', listener);

    await expect(api.invoke('files_list')).rejects.toThrow();
    const detail = listener.mock.calls[0][0].detail;
    expect(detail.code).toBe('state_error');
    expect(detail.message).toBe('failed to load state');

    window.removeEventListener('imgcore:api-error', listener);
  });

  it('falls back to raw message when error is not JSON', async () => {
    vi.mocked(invoke).mockRejectedValue(new Error('Network error'));

    const listener = vi.fn();
    window.addEventListener('imgcore:api-error', listener);

    await expect(api.invoke('files_list')).rejects.toThrow();
    const detail = listener.mock.calls[0][0].detail;
    expect(detail.code).toBe('unknown_error');
    expect(detail.message).toContain('Network error');

    window.removeEventListener('imgcore:api-error', listener);
  });

  // —— Tauri v2 结构化错误（F08）——
  // v2 后端 ApiError(Serialize) 序列化为 JSON 对象作为 reject 值，
  // String(err) 为 "[object Object]"，必须对象直取
  it('parses structured object rejection (Tauri v2)', async () => {
    vi.mocked(invoke).mockRejectedValue({
      code: 'state_error',
      message: 'failed to load state',
      details: {},
    });

    const listener = vi.fn();
    window.addEventListener('imgcore:api-error', listener);

    await expect(api.invoke('files_list')).rejects.toThrow();
    const detail = listener.mock.calls[0][0].detail;
    expect(detail.code).toBe('state_error');
    expect(detail.message).toBe('failed to load state');
    expect(detail.error).toBe('[object Object]'); // 原始拒绝值保持原样

    window.removeEventListener('imgcore:api-error', listener);
  });

  it('parses { error: {...} } wrapped object rejection (Tauri v2)', async () => {
    vi.mocked(invoke).mockRejectedValue({
      error: { code: 'io_error', message: 'cannot read file' },
    });

    const listener = vi.fn();
    window.addEventListener('imgcore:api-error', listener);

    await expect(api.invoke('files_list')).rejects.toThrow();
    const detail = listener.mock.calls[0][0].detail;
    expect(detail.code).toBe('io_error');
    expect(detail.message).toBe('cannot read file');

    window.removeEventListener('imgcore:api-error', listener);
  });

  it('parses JSON string rejection (Tauri v2)', async () => {
    vi.mocked(invoke).mockRejectedValue(
      '{"code":"state_error","message":"failed to load state","details":{}}'
    );

    const listener = vi.fn();
    window.addEventListener('imgcore:api-error', listener);

    await expect(api.invoke('files_list')).rejects.toThrow();
    const detail = listener.mock.calls[0][0].detail;
    expect(detail.code).toBe('state_error');
    expect(detail.message).toBe('failed to load state');

    window.removeEventListener('imgcore:api-error', listener);
  });

  it('falls back to unknown_error for plain string rejection', async () => {
    vi.mocked(invoke).mockRejectedValue('Network error');

    const listener = vi.fn();
    window.addEventListener('imgcore:api-error', listener);

    await expect(api.invoke('files_list')).rejects.toThrow();
    const detail = listener.mock.calls[0][0].detail;
    expect(detail.code).toBe('unknown_error');
    expect(detail.message).toBe('Network error');

    window.removeEventListener('imgcore:api-error', listener);
  });
});

describe('previewApi', () => {
  beforeEach(() => {
    vi.clearAllMocks();
  });

  it('request calls preview.request command', async () => {
    vi.mocked(invoke).mockResolvedValue('render-123');

    const result = await previewApi.request('file-1', 'pipeline-1');

    expect(invoke).toHaveBeenCalledWith('preview_request', { fileId: 'file-1', pipelineId: 'pipeline-1' });
    expect(result).toBe('render-123');
  });

  it('status calls preview.status command', async () => {
    const mockResponse = { state: 'done' as const, progress: 100 };
    vi.mocked(invoke).mockResolvedValue(mockResponse);

    const result = await previewApi.status('render-123');

    expect(invoke).toHaveBeenCalledWith('preview_status', { renderId: 'render-123' });
    expect(result).toEqual(mockResponse);
  });

  it('cancel calls preview.cancel command', async () => {
    vi.mocked(invoke).mockResolvedValue(undefined);

    await previewApi.cancel('render-123');

    expect(invoke).toHaveBeenCalledWith('preview_cancel', { renderId: 'render-123' });
  });
});

describe('batchApi', () => {
  beforeEach(() => {
    vi.clearAllMocks();
  });

  it('start sends batch params with camelCase keys (F11)', async () => {
    vi.mocked(invoke).mockResolvedValue('batch-1');

    await batchApi.start('preset-1', ['f1', 'f2'], {
      concurrency: 2,
      retryCount: 1,
      retryDelaySec: 3,
      onError: 'skip',
      outputDir: '/tmp/out',
    });

    // 后端 BatchParamsInput #[serde(rename_all="camelCase")]——snake_case 键
    // 会被 serde 静默忽略，故发出的键必须为 camelCase
    expect(invoke).toHaveBeenCalledWith('batch_start', {
      req: {
        presetId: 'preset-1',
        fileIds: ['f1', 'f2'],
        params: {
          concurrency: 2,
          retryCount: 1,
          retryDelaySec: 3,
          onError: 'skip',
          outputDir: '/tmp/out',
        },
      },
    });
    // 键名必须显式是 camelCase（不允许 snake_case 混入）
    const args = vi.mocked(invoke).mock.calls[0][1] as {
      req: { params: Record<string, unknown> };
    };
    expect(Object.keys(args.req.params).sort()).toEqual(
      ['concurrency', 'retryCount', 'retryDelaySec', 'onError', 'outputDir'].sort(),
    );
  });

  it('cancel/pause/resume pass batchId through', async () => {
    vi.mocked(invoke).mockResolvedValue(undefined);

    await batchApi.cancel('batch-9');
    expect(invoke).toHaveBeenCalledWith('batch_cancel', { batchId: 'batch-9' });

    await batchApi.pause('batch-9');
    expect(invoke).toHaveBeenCalledWith('batch_pause', { batchId: 'batch-9' });

    await batchApi.resume('batch-9');
    expect(invoke).toHaveBeenCalledWith('batch_resume', { batchId: 'batch-9' });
  });
});
