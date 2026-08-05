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
  // F07：非单字符键（如 F6）也统一小写比较——旧实现只对单字符键 toLowerCase，
  // binding.key='F6' 时 targetKey='f6' 与 e.key='F6' 恒不匹配
  const key = e.key.toLowerCase();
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
