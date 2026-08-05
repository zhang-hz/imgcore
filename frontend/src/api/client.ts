import { invoke } from '@tauri-apps/api/core';
import { listen, type UnlistenFn } from '@tauri-apps/api/event';
import { useLogStore } from '../stores/useLogStore';

/**
 * 从 Tauri invoke 拒绝值中提取 { code, message }。
 * 兼容三类输入：
 *  ① 结构化对象（Tauri v2：后端 ApiError 经 serde 序列化后的 reject 值，
 *     String(err) 为 "[object Object]"，需对象直取；兼容 { error: {...} } 包裹形式）
 *  ② JSON 字符串（'{"code":"...","message":"..."}'）
 *  ③ 普通字符串（v1 兜底格式 'Error invoking RPC: cmd: {...}'，提取 '{' 之后子串再解析）
 * 均无法解析时回退为原始消息 + code='unknown_error'。
 */
function parseInvokeError(err: unknown): { code: string; message: string } {
  // 统一取得原始表达：对象优先取其 message 字段（Error 实例或结构化错误），其余用 String(err)
  let raw: string;
  let directCode: string | undefined;
  if (err !== null && typeof err === 'object') {
    const obj = err as Record<string, unknown>;
    raw = typeof obj.message === 'string' ? obj.message : String(err);
    if (typeof obj.code === 'string') directCode = obj.code;
    // 兼容 { error: { code, message } } 包裹形式
    const inner = obj.error;
    if (inner !== null && typeof inner === 'object') {
      const errObj = inner as Record<string, unknown>;
      if (typeof errObj.code === 'string') directCode = errObj.code;
      if (typeof errObj.message === 'string') raw = errObj.message;
    }
  } else {
    raw = String(err);
  }

  let code = 'unknown_error';
  let message = raw;
  try {
    // 先整体解析（JSON 字符串形式）
    const parsed = JSON.parse(raw);
    if (parsed !== null && typeof parsed === 'object') {
      if (typeof parsed.code === 'string') code = parsed.code;
      if (typeof parsed.message === 'string') message = parsed.message;
    }
  } catch {
    // 提取 '{' 之后子串再解析，兼容 v1 'Error invoking RPC: cmd: {...}' 前导文本
    const jsonStart = raw.indexOf('{');
    if (jsonStart >= 0) {
      try {
        const parsed = JSON.parse(raw.slice(jsonStart));
        if (parsed !== null && typeof parsed === 'object') {
          if (typeof parsed.code === 'string') code = parsed.code;
          if (typeof parsed.message === 'string') message = parsed.message;
        }
      } catch {
        // 均无法解析，保留原始消息
      }
    }
  }

  // 对象直取（Tauri v2 结构化错误）；未从 JSON 中解析出 code 时回退对象 code
  if (code === 'unknown_error' && directCode) code = directCode;

  return { code, message };
}

class ApiClient {
  async invoke<T>(cmd: string, args?: Record<string, unknown>): Promise<T> {
    try {
      const result = await invoke<T>(cmd, args);
      useLogStore.getState().add({ code: 'invoke_ok', message: cmd, level: 'info' });
      return result;
    } catch (err) {
      console.error(`[API] ${cmd} failed:`, err);
      // 解析 Tauri 拒绝值：v2 结构化对象 / JSON 字符串 / v1 字符串兜底
      const { code, message } = parseInvokeError(err);
      // Dispatch toast event — the Toast system will pick it up
      window.dispatchEvent(
        new CustomEvent('imgcore:api-error', {
          detail: { cmd, code, message, error: String(err) },
        })
      );
      // 失败也写入日志体系（在 toast 派发之后，不干扰 toast 行为）
      useLogStore.getState().add({
        code: 'invoke_error',
        message: `${cmd}: ${code}`,
        level: 'error',
      });
      throw err;
    }
  }

  async listen<T>(event: string, handler: (payload: T) => void): Promise<UnlistenFn> {
    return listen<T>(event, ({ payload }) => handler(payload));
  }
}

export const api = new ApiClient();
