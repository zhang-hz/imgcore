import { useEffect, type ReactNode } from 'react';
import { createPortal } from 'react-dom';
import { makeStyles } from '@fluentui/react-components';

const useStyles = makeStyles({
  overlay: {
    position: 'fixed',
    inset: 0,
    background: 'rgba(0,0,0,0.55)',
    zIndex: 9000,
    display: 'flex',
    alignItems: 'center',
    justifyContent: 'center',
  },
  dialog: {
    background: 'var(--neutralBg2)',
    border: '1px solid var(--neutralStroke1)',
    borderRadius: 'var(--radiusXLarge)',
    boxShadow: '0 16px 64px rgba(0,0,0,0.6)',
    display: 'flex',
    flexDirection: 'column',
    maxHeight: '90vh',
  },
});

interface ModalProps {
  open: boolean;
  onClose: () => void;
  width?: number;
  children: ReactNode;
}

export function Modal({ open, onClose, width = 500, children }: ModalProps) {
  const styles = useStyles();

  useEffect(() => {
    if (!open) return;
    const handleEscape = (e: KeyboardEvent) => {
      if (e.key === 'Escape') onClose();
    };
    window.addEventListener('keydown', handleEscape);
    return () => window.removeEventListener('keydown', handleEscape);
  }, [open, onClose]);

  if (!open) return null;

  return createPortal(
    <div className={styles.overlay} onClick={(e) => { if (e.target === e.currentTarget) onClose(); }} data-testid="modal">
      <div className={styles.dialog} style={{ width }} onClick={(e) => e.stopPropagation()}>
        {children}
      </div>
    </div>,
    document.body,
  );
}
