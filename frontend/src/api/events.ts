import { api } from './client';
import { useLogStore } from '../stores/useLogStore';
import type { AppEventPayload, LogEntryPayload, LogErrorPayload } from '../types/events';

// Store references — set during setupEventListeners
export interface StoreActions {
  onBatchProgress: (p: AppEventPayload & { kind: 'batch_progress' }) => void;
  onPreviewUpdated: (p: AppEventPayload & { kind: 'preview_updated' }) => void;
  onThumbnailReady: (p: AppEventPayload & { kind: 'thumbnail_ready' }) => void;
  onStateChanged: (p: AppEventPayload & { kind: 'state_changed' }) => void;
  onSettingsChanged: () => void;
  onLogEntry: (p: LogEntryPayload) => void;
}

export type StoreRefs = Partial<StoreActions>;

let stores: StoreRefs = {};
let unlisten: (() => void) | null = null;
// F01：in-flight 守卫——api.listen 是异步的，`if (unlisten) return` 只在
// await 解析后生效。StrictMode（mount→cleanup→mount）下两次 setup 的
// listen 都在途时双双通过守卫 → 双重订阅、fn1 泄漏。pending 标志保证
// 并发 setup 只注册一份监听（守卫改为 pending 标志，audit 建议方案之一）。
let setupPending = false;

export function registerEventStores(refs: StoreRefs) {
  stores = refs;
}

export async function setupEventListeners() {
  if (unlisten || setupPending) return;
  setupPending = true;
  try {
    unlisten = await api.listen<AppEventPayload>('app_event', (payload) => {
      switch (payload.kind) {
        case 'batch_progress':
          stores.onBatchProgress?.(payload);
          break;
        case 'preview_updated':
          stores.onPreviewUpdated?.(payload);
          break;
        case 'thumbnail_ready':
          stores.onThumbnailReady?.(payload);
          break;
        case 'log_entry':
          // 后端日志桥（T3a/T3b）：`{ kind: 'log_entry', entry: BackendLogEntry }`。
          // 判别联合收窄为 LogEntryPayload，entry 字段为 snake_case（与后端 serde 一致）。
          stores.onLogEntry?.(payload);
          break;
        case 'log_error':
          {
            const p = payload as LogErrorPayload;
            useLogStore.getState().add({
              source: 'backend',
              level: p.severity === 'fatal' ? 'error' : 'warn',
              code: 'log_error',
              message: p.error,
              fileId: p.file_id,
            });
            // 不再仅 console.error——同时保留 dev 可见性
            console.warn('[Event] log_error:', payload);
          }
          break;
        case 'state_changed':
          stores.onStateChanged?.(payload);
          break;
        case 'settings_changed':
          stores.onSettingsChanged?.();
          break;
      }
    });
  } finally {
    setupPending = false;
  }
}

export function teardownEventListeners() {
  unlisten?.();
  unlisten = null;
}
