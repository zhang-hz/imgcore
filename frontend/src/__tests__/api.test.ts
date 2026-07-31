import { describe, it, expect, vi, beforeEach } from 'vitest';
import { invoke } from '@tauri-apps/api/core';
import { api } from '../api/client';
import { previewApi } from '../api/preview';

describe('api', () => {
  beforeEach(() => {
    vi.clearAllMocks();
  });

  it('dispatches imgcore:api-error event on failure', async () => {
    vi.mocked(invoke).mockRejectedValue(new Error('API error'));

    const listener = vi.fn();
    window.addEventListener('imgcore:api-error', listener);

    await expect(api.invoke('test.cmd')).rejects.toThrow();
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
});

describe('previewApi', () => {
  beforeEach(() => {
    vi.clearAllMocks();
  });

  it('request calls preview.request command', async () => {
    vi.mocked(invoke).mockResolvedValue('render-123');

    const result = await previewApi.request('file-1', 'pipeline-1');

    expect(invoke).toHaveBeenCalledWith('preview.request', { fileId: 'file-1', pipelineId: 'pipeline-1' });
    expect(result).toBe('render-123');
  });

  it('status calls preview.status command', async () => {
    const mockResponse = { state: 'done' as const, progress: 100 };
    vi.mocked(invoke).mockResolvedValue(mockResponse);

    const result = await previewApi.status('render-123');

    expect(invoke).toHaveBeenCalledWith('preview.status', { renderId: 'render-123' });
    expect(result).toEqual(mockResponse);
  });

  it('cancel calls preview.cancel command', async () => {
    vi.mocked(invoke).mockResolvedValue(undefined);

    await previewApi.cancel('render-123');

    expect(invoke).toHaveBeenCalledWith('preview.cancel', { renderId: 'render-123' });
  });
});
