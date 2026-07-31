import { api } from './client';
import { useLogStore } from '../stores/useLogStore';
import type { AppEventPayload, LogEntryPayload, LogErrorPayload } from '../types/events';

// Store references — set during setupEventListeners
interface StoreActions {
  onBatchProgress: (p: AppEventPayload & { kind: 'batch_progress' }) => void;
  onPreviewUpdated: (p: AppEventPayload & { kind: 'preview_updated' }) => void;
  onThumbnailReady: (p: AppEventPayload & { kind: 'thumbnail_ready' }) => void;
  onStateChanged: (p: AppEventPayload & { kind: 'state_changed' }) => void;
  onSettingsChanged: () => void;
  onLogEntry: (p: LogEntryPayload) => void;
}

type StoreRefs = Partial<StoreActions>;

let stores: StoreRefs = {};
let unlisten: (() => void) | null = null;

export function registerEventStores(refs: StoreRefs) {
  stores = refs;
}

export async function setupEventListeners() {
  if (unlisten) return;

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
}

export function teardownEventListeners() {
  unlisten?.();
  unlisten = null;
}
