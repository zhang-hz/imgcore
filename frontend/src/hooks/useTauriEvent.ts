import { useEffect, useRef, useCallback } from 'react';
import { listen, type UnlistenFn } from '@tauri-apps/api/event';
import type { AppEvent } from '../types/events';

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

/** Listen to all imgcore app events */
export function useAppEvents() {
  const handleBatchProgress = useCallback((payload: unknown) => {
    const event = payload as AppEvent;
    if (event.kind === 'batch_progress') {
      // Will be wired to useBatchStore in T30
    }
  }, []);

  useTauriEvent('app_event', handleBatchProgress);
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
