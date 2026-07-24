import { useEffect, useRef } from 'react';
import { listen, type UnlistenFn } from '@tauri-apps/api/event';
import type { AppEvent } from '../types/events';
import { useBatchStore } from '../stores/useBatchStore';
import { useAppStore } from '../stores/useAppStore';
import { useSettingsStore } from '../stores/useSettingsStore';
import { useFilmstripStore } from '../stores/useFilmstripStore';

export type EventHandler<T = unknown> = (payload: T) => void;

export function useTauriEvent<T = unknown>(eventName: string, handler: EventHandler<T>) {
  const handlerRef = useRef<EventHandler<T>>(handler);
  handlerRef.current = handler;

  useEffect(() => {
    let unlisten: UnlistenFn | undefined;

    const setup = async () => {
      unlisten = await listen<T>(eventName, (event) => {
        handlerRef.current(event.payload);
      });
    };

    setup();

    return () => {
      if (unlisten) unlisten();
    };
  }, [eventName]);
}

/** Listen to all imgcore app events and route to respective stores */
export function useAppEvents() {
  useTauriEvent<AppEvent>('app_event', (payload) => {
    switch (payload.kind) {
      case 'batch_progress': {
        const { batchId, success, failed } = payload.progress;
        useBatchStore.getState().updateJobState(batchId, 'running');
        for (let i = 0; i < success; i++) {
          useBatchStore.getState().incrementCompleted(batchId);
        }
        for (let i = 0; i < failed; i++) {
          useBatchStore.getState().incrementFailed(batchId);
        }
        break;
      }
      case 'preview_updated': {
        console.debug(`Preview updated: node=${payload.nodeId} status=${payload.status}`);
        break;
      }
      case 'thumbnail_ready': {
        useFilmstripStore.getState().setThumbnail(payload.fileId, `image://${payload.imageId}`);
        break;
      }
      case 'log_error': {
        useBatchStore.getState().addLogEntry({
          id: `err_${Date.now()}`,
          timestamp: Date.now(),
          level: 'error',
          message: payload.error,
          fileId: payload.fileId,
        });
        break;
      }
      case 'state_changed': {
        useAppStore.getState().setIsDirty(true);
        break;
      }
      case 'settings_changed': {
        useSettingsStore.getState().loadSettings();
        break;
      }
    }
  });
}

/** Typed event listener for specific event kinds */
export function useTypedTauriEvent<T>(
  eventName: string,
  handler: (payload: T) => void,
  deps: unknown[] = [],
) {
  useEffect(() => {
    let unlisten: UnlistenFn | undefined;
    const setup = async () => {
      unlisten = await listen<T>(eventName, (event) => {
        handler(event.payload);
      });
    };
    setup();
    return () => { if (unlisten) unlisten(); };
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [eventName, ...deps]);
}
