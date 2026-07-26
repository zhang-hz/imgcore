import { useEffect } from 'react';

export interface KeyBinding {
  key: string;
  ctrl?: boolean;
  shift?: boolean;
  alt?: boolean;
  handler: () => void;
  description?: string;
  preventDefault?: boolean;
}

function matchEvent(e: KeyboardEvent, binding: KeyBinding): boolean {
  const key = e.key.length === 1 ? e.key.toLowerCase() : e.key;
  const targetKey = binding.key.toLowerCase();
  const ctrl = binding.ctrl ?? false;
  const shift = binding.shift ?? false;
  const alt = binding.alt ?? false;

  return (
    key === targetKey &&
    e.ctrlKey === ctrl &&
    e.shiftKey === shift &&
    e.altKey === alt
  );
}

// Skip global shortcuts when user is typing in an input
function isInputTarget(e: KeyboardEvent): boolean {
  const tag = (e.target as HTMLElement)?.tagName;
  return tag === 'INPUT' || tag === 'TEXTAREA' || tag === 'SELECT';
}

export function useKeyboard(bindings: KeyBinding[]) {
  useEffect(() => {
    const handler = (e: KeyboardEvent) => {
      if (isInputTarget(e)) return;

      for (const binding of bindings) {
        if (matchEvent(e, binding)) {
          if (binding.preventDefault !== false) {
            e.preventDefault();
          }
          binding.handler();
          return;
        }
      }
    };

    window.addEventListener('keydown', handler);
    return () => window.removeEventListener('keydown', handler);
  }, [bindings]);
}
