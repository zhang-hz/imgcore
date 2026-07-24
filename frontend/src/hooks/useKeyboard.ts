import { useEffect, useCallback, useRef } from 'react';

export interface KeyBinding {
  key: string;
  ctrl?: boolean;
  shift?: boolean;
  alt?: boolean;
  meta?: boolean;
  handler: (e: KeyboardEvent) => void;
  description: string;
  /** Prevent default browser behavior */
  preventDefault?: boolean;
}

export type KeyBindingMap = Record<string, KeyBinding>;

export function useKeyboard(bindings: KeyBinding[]) {
  const bindingsRef = useRef(bindings);
  bindingsRef.current = bindings;

  const handleKeyDown = useCallback((e: KeyboardEvent) => {
    for (const binding of bindingsRef.current) {
      const ctrl = binding.ctrl ?? false;
      const shift = binding.shift ?? false;
      const alt = binding.alt ?? false;
      const meta = binding.meta ?? false;

      // Don't match if user is typing in an input
      const target = e.target as HTMLElement;
      if (target.tagName === 'INPUT' || target.tagName === 'TEXTAREA' || target.isContentEditable) {
        continue;
      }

      const keyMatch = e.key.toLowerCase() === binding.key.toLowerCase();
      const modMatch =
        e.ctrlKey === ctrl && e.shiftKey === shift && e.altKey === alt && e.metaKey === meta;

      if (keyMatch && modMatch) {
        if (binding.preventDefault !== false) {
          e.preventDefault();
          e.stopPropagation();
        }
        binding.handler(e);
        return;
      }
    }
  }, []);

  useEffect(() => {
    window.addEventListener('keydown', handleKeyDown);
    return () => window.removeEventListener('keydown', handleKeyDown);
  }, [handleKeyDown]);
}

/** Create a keybinding string for display (e.g., "Ctrl+Z") */
export function formatKeyBinding(binding: KeyBinding): string {
  const parts: string[] = [];
  if (binding.ctrl) parts.push('Ctrl');
  if (binding.shift) parts.push('Shift');
  if (binding.alt) parts.push('Alt');
  if (binding.meta) parts.push('Cmd');
  parts.push(binding.key.toUpperCase());
  return parts.join('+');
}
