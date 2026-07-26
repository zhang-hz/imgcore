import { useEffect, useState } from 'react';
import { createPortal } from 'react-dom';
import { makeStyles, tokens } from '@fluentui/react-components';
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
    background: '#292929',
    border: '1px solid #383838',
    boxShadow: '0 4px 16px rgba(0,0,0,0.4)',
    minWidth: '280px',
    maxWidth: '400px',
    pointerEvents: 'auto',
    animation: 'slideIn 200ms ease-out',
    '@keyframes slideIn': {
      from: { transform: 'translateX(100%)', opacity: 0 },
      to: { transform: 'translateX(0)', opacity: 1 },
    },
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
    color: '#f5f5f5',
  },
  message: {
    fontSize: '10px',
    color: '#adadad',
    marginTop: '2px',
    lineHeight: 1.4,
  },
  action: {
    marginTop: '4px',
    padding: '2px 8px',
    fontSize: '10px',
    color: '#479ef5',
    cursor: 'pointer',
    borderRadius: '2px',
    border: 'none',
    background: 'transparent',
    ':hover': {
      background: '#333333',
    },
  },
  close: {
    padding: '2px 4px',
    fontSize: '10px',
    color: '#505050',
    cursor: 'pointer',
    background: 'transparent',
    border: 'none',
    ':hover': {
      color: '#adadad',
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
    <div className={styles.toast}>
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
      <button className={styles.close} onClick={onDismiss}>✕</button>
    </div>
  );
}

export function ToastContainer() {
  const styles = useStyles();
  const toasts = useToastStore((s) => s.toasts);
  const dismissToast = useToastStore((s) => s.dismissToast);

  if (toasts.length === 0) return null;

  return createPortal(
    <div className={styles.container}>
      {toasts.map((toast) => (
        <ToastItem key={toast.id} toast={toast} onDismiss={() => dismissToast(toast.id)} />
      ))}
    </div>,
    document.body
  );
}
