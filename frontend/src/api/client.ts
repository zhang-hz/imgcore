import { invoke } from '@tauri-apps/api/core';
import { listen, type UnlistenFn } from '@tauri-apps/api/event';

class ApiClient {
  async invoke<T>(cmd: string, args?: Record<string, unknown>): Promise<T> {
    try {
      return await invoke<T>(cmd, args);
    } catch (err) {
      console.error(`[API] ${cmd} failed:`, err);
      // Parse ApiError JSON embedded in the Tauri invoke rejection message
      let code = 'unknown_error';
      let message = String(err);
      try {
        const raw = String(err);
        const jsonStart = raw.indexOf('{');
        if (jsonStart >= 0) {
          const parsed = JSON.parse(raw.slice(jsonStart));
          if (parsed.code) code = parsed.code;
          if (parsed.message) message = parsed.message;
        }
      } catch {
        // 非 JSON 错误，保留原始消息
      }
      // Dispatch toast event — the Toast system will pick it up
      window.dispatchEvent(
        new CustomEvent('imgcore:api-error', {
          detail: { cmd, code, message, error: String(err) },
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
