import { describe, it, expect, vi, beforeEach } from 'vitest';
import { invoke } from '@tauri-apps/api/core';
import { api } from '../api/client';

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
});
