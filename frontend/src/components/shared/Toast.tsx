import { useEffect } from 'react';
import { createPortal } from 'react-dom';
import { makeStyles } from '@fluentui/react-components';
import { useToastStore, type Toast } from '../../stores/useToastStore';

const useStyles = makeStyles({
  container: {
    position: 'fixed',
    bottom: '48px',
    right: '16px',
    zIndex: 10000,
    display: 'flex',
    flexDirection: 'column',
    gap: '8px',
    pointerEvents: 'none',
  },
  toast: {
    display: 'flex',
    alignItems: 'flex-start',
    gap: '8px',
    padding: '10px 14px',
    borderRadius: '6px',
    background: 'var(--neutralBg3)',
    border: '1px solid var(--neutralStroke1)',
    boxShadow: '0 4px 16px var(--shadow4)',
    minWidth: '280px',
    maxWidth: '400px',
    pointerEvents: 'auto',
    animation: 'slideIn 200ms ease-out',
  },
  icon: {
    fontSize: '14px',
    flexShrink: 0,
    marginTop: '1px',
  },
  content: {
    flex: 1,
  },
  title: {
    fontSize: '12px',
    fontWeight: 600,
    color: 'var(--neutralFg1)',
  },
  message: {
    fontSize: '10px',
    color: 'var(--neutralFg2)',
    marginTop: '2px',
    lineHeight: 1.4,
  },
  action: {
    marginTop: '4px',
    padding: '2px 8px',
    fontSize: '10px',
    color: 'var(--brandFg1)',
    cursor: 'pointer',
    borderRadius: '2px',
    border: 'none',
    background: 'transparent',
    ':hover': {
      background: 'var(--neutralBg4)',
    },
  },
  close: {
    padding: '2px 4px',
    fontSize: '10px',
    color: 'var(--neutralFg4)',
    cursor: 'pointer',
    background: 'transparent',
    border: 'none',
    ':hover': {
      color: 'var(--neutralFg2)',
    },
  },
});

const TYPE_ICONS: Record<Toast['type'], string> = {
  success: '✅',
  error: '❌',
  warning: '⚠️',
  info: 'ℹ️',
};

function ToastItem({ toast, onDismiss }: { toast: Toast; onDismiss: () => void }) {
  const styles = useStyles();

  return (
    <div className={styles.toast} data-testid="toast-item">
      <span className={styles.icon}>{TYPE_ICONS[toast.type]}</span>
      <div className={styles.content}>
        <div className={styles.title}>{toast.title}</div>
        {toast.message && <div className={styles.message}>{toast.message}</div>}
        {toast.action && (
          <button className={styles.action} onClick={toast.action.onClick}>
            {toast.action.label}
          </button>
        )}
      </div>
      <button className={styles.close} onClick={onDismiss} aria-label="Close">✕</button>
    </div>
  );
}

export function ToastContainer() {
  const styles = useStyles();
  const toasts = useToastStore((s) => s.toasts);
  const dismissToast = useToastStore((s) => s.dismissToast);

  // Listen for API errors and show toasts automatically
  useEffect(() => {
    const handler = ((e: CustomEvent) => {
      const detail = e.detail;
      // Prefer the parsed backend message; fall back to the raw error / code
      const message =
        detail.message && detail.message !== String(detail.error)
          ? detail.message
          : `Code: ${detail.code ?? 'unknown_error'}`;
      useToastStore.getState().showToast({
        type: 'error',
        title: `Command failed: ${detail.cmd}`,
        message,
      });
    }) as EventListener;

    window.addEventListener('imgcore:api-error', handler);
    return () => window.removeEventListener('imgcore:api-error', handler);
  }, []);

  if (toasts.length === 0) return null;

  return createPortal(
    <div className={styles.container} data-testid="toast-container">
      {toasts.map((toast) => (
        <ToastItem key={toast.id} toast={toast} onDismiss={() => dismissToast(toast.id)} />
      ))}
    </div>,
    document.body
  );
}
