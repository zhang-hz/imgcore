import { invoke } from '@tauri-apps/api/core';
import { listen, type UnlistenFn } from '@tauri-apps/api/event';

class ApiClient {
  async invoke<T>(cmd: string, args?: Record<string, unknown>): Promise<T> {
    try {
      return await invoke<T>(cmd, args);
    } catch (err) {
      console.error(`[API] ${cmd} failed:`, err);
      // Dispatch toast event — the Toast system will pick it up
      window.dispatchEvent(
        new CustomEvent('imgcore:api-error', {
          detail: { cmd, error: String(err) },
        })
      );
      throw err;
    }
  }

  async listen<T>(event: string, handler: (payload: T) => void): Promise<UnlistenFn> {
    return listen<T>(event, ({ payload }) => handler(payload));
  }
}

export const api = new ApiClient();
