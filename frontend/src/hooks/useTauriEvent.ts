import { useEffect } from 'react';
import { setupEventListeners, teardownEventListeners } from '../api/events';

/**
 * Sets up all Tauri app_event listeners on mount and tears down on unmount.
 * Should be called once at the App level.
 */
export function useAppEvents() {
  useEffect(() => {
    setupEventListeners();
    return () => {
      teardownEventListeners();
    };
  }, []);
}
