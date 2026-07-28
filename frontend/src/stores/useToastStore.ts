import { create } from 'zustand';

export interface Toast {
  id: string;
  type: 'success' | 'error' | 'warning' | 'info';
  title: string;
  message?: string;
  duration?: number;
  action?: { label: string; onClick: () => void };
}

interface ToastState {
  toasts: Toast[];
  showToast: (toast: Omit<Toast, 'id'> & { id?: string }) => void;
  dismissToast: (id: string) => void;
}

const DEFAULT_DURATIONS: Record<Toast['type'], number> = {
  success: 3000,
  error: 8000,
  warning: 5000,
  info: 4000,
};

const toastTimers = new Map<string, ReturnType<typeof setTimeout>>();

let nextId = 1;

export const useToastStore = create<ToastState>()((set) => ({
  toasts: [],

  showToast: (toast) => {
    const id = toast.id ?? `toast_${nextId++}`;
    const duration = toast.duration ?? DEFAULT_DURATIONS[toast.type];

    set((s) => {
      // Deduplicate by title
      const existing = s.toasts.find((t) => t.title === toast.title);
      if (existing) return s;
      return { toasts: [...s.toasts.slice(-4), { ...toast, id, duration }] };
    });

    // Auto-dismiss
    if (duration > 0) {
      const timer = setTimeout(() => {
        set((state) => ({ toasts: state.toasts.filter((t) => t.id !== id) }));
        toastTimers.delete(id);
      }, duration);
      toastTimers.set(id, timer);
    }
  },

  dismissToast: (id) => {
    const timer = toastTimers.get(id);
    if (timer) {
      clearTimeout(timer);
      toastTimers.delete(id);
    }
    set((s) => ({ toasts: s.toasts.filter((t) => t.id !== id) }));
  },
}));
