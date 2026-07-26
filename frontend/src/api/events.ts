import { api } from './client';
import type {
  AppEvent,
} from '../types/events';

// Store references — set during setupEventListeners
interface StoreActions {
  onBatchProgress: (p: AppEvent & { kind: 'batch_progress' }) => void;
  onPreviewUpdated: (p: AppEvent & { kind: 'preview_updated' }) => void;
  onThumbnailReady: (p: AppEvent & { kind: 'thumbnail_ready' }) => void;
  onStateChanged: (p: AppEvent & { kind: 'state_changed' }) => void;
  onSettingsChanged: () => void;
}

type StoreRefs = Partial<StoreActions>;

let stores: StoreRefs = {};
let unlisten: (() => void) | null = null;

export function registerEventStores(refs: StoreRefs) {
  stores = refs;
}

export async function setupEventListeners() {
  if (unlisten) return;

  unlisten = await api.listen<AppEvent>('app_event', (payload) => {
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
      case 'log_error':
        console.error('[Event] log_error:', payload);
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
