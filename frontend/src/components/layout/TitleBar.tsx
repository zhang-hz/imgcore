import { useEffect, useState } from 'react';
import { makeStyles } from '@fluentui/react-components';
import { useAppStore } from '../../stores/useAppStore';
import { SettingsDialog } from '../settings/SettingsDialog';
import type { AppMode } from '../../types/image';

const useStyles = makeStyles({
  titleBar: {
    height: '44px',
    display: 'flex',
    alignItems: 'center',
    padding: '0 16px',
    background: 'var(--neutralBg1)',
    borderBottom: '1px solid var(--neutralStroke1)',
    flexShrink: 0,
    userSelect: 'none',
  },
  appIcon: {
    width: '24px',
    height: '24px',
    borderRadius: '4px',
    background: 'var(--brandFg1)',
    display: 'flex',
    alignItems: 'center',
    justifyContent: 'center',
    color: 'var(--neutralBg1)',
    fontSize: '14px',
    fontWeight: 700,
    marginRight: '8px',
  },
  appName: {
    fontSize: '13px',
    fontWeight: 600,
    color: 'var(--neutralFg1)',
    marginRight: '16px',
  },
  modeSwitch: {
    display: 'flex',
    background: 'var(--neutralBg1)',
    padding: '2px',
    borderRadius: '4px',
    gap: '2px',
  },
  modeTab: {
    padding: '4px 14px',
    minWidth: '72px',
    textAlign: 'center' as const,
    borderRadius: '2px',
    fontSize: '12px',
    cursor: 'pointer',
    border: 'none',
    background: 'transparent',
    color: 'var(--neutralFg3)',
    transition: 'background 120ms, color 120ms',
    ':hover': {
      background: 'var(--neutralBg3)',
      color: 'var(--neutralFg2)',
    },
  },
  modeTabActive: {
    background: 'var(--brandFg1)',
    color: '#ffffff',
    fontWeight: 500,
    ':hover': {
      background: 'var(--brandFg1)',
      color: '#ffffff',
    },
  },
  spacer: {
    flex: 1,
  },
  backendIndicator: {
    display: 'flex',
    alignItems: 'center',
    gap: '5px',
    padding: '4px 8px',
    borderRadius: '2px',
    fontSize: '10px',
    cursor: 'default',
    ':hover': {
      background: 'var(--neutralBg3)',
    },
  },
  backendDot: {
    width: '7px',
    height: '7px',
    borderRadius: '50%',
  },
  settingsBtn: {
    width: '32px',
    height: '32px',
    display: 'flex',
    alignItems: 'center',
    justifyContent: 'center',
    borderRadius: '4px',
    cursor: 'pointer',
    border: 'none',
    background: 'transparent',
    color: 'var(--neutralFg4)',
    fontSize: '16px',
    marginLeft: '4px',
    ':hover': {
      background: 'var(--neutralBg4)',
      color: 'var(--neutralFg1)',
    },
  },
});

const MODE_LABELS: Record<AppMode, string> = {
  library: 'Library',
  develop: 'Develop',
  batch: 'Batch',
  edit: 'Edit',
};

const MODES: AppMode[] = ['library', 'develop', 'batch'];

const BACKEND_COLORS: Record<string, string> = {
  connected: 'var(--successFg)',
  connecting: 'var(--warningFg)',
  disconnected: 'var(--dangerFg)',
};

const BACKEND_LABELS: Record<string, string> = {
  connected: 'Connected',
  connecting: 'Connecting…',
  disconnected: 'Disconnected',
};

export function TitleBar() {
  const styles = useStyles();
  const mode = useAppStore((s) => s.mode);
  const setMode = useAppStore((s) => s.setMode);
  const backendStatus = useAppStore((s) => s.backendStatus);
  const [settingsOpen, setSettingsOpen] = useState(false);

  // F07：Ctrl+, 派发 imgcore:open-settings——本组件监听打开设置对话框
  // （此前事件全仓无监听者，快捷键无效）
  useEffect(() => {
    const onOpenSettings = () => setSettingsOpen(true);
    window.addEventListener('imgcore:open-settings', onOpenSettings);
    return () => window.removeEventListener('imgcore:open-settings', onOpenSettings);
  }, []);

  return (
    <>
      <div className={styles.titleBar} data-tauri-drag-region data-testid="titlebar">
        <div className={styles.appIcon} data-testid="app-icon">◆</div>
        <div className={styles.appName} data-testid="app-title">PhotoPipeline</div>

        <div className={styles.modeSwitch} data-testid="mode-switch">
          {MODES.map((m) => (
            <button
              key={m}
              className={`${styles.modeTab} ${mode === m ? styles.modeTabActive : ''}`}
              onClick={() => setMode(m)}
              data-testid={`switch-${m}`}
            >
              {MODE_LABELS[m]}
            </button>
          ))}
        </div>

        <div className={styles.spacer} />

        <div className={styles.backendIndicator} data-testid="backend-indicator">
          <div
            className={styles.backendDot}
            style={{ background: BACKEND_COLORS[backendStatus] ?? '#d13447' }}
            data-testid="backend-dot"
          />
          <span style={{ color: 'var(--neutralFg3)' }} data-testid="backend-label">
            {BACKEND_LABELS[backendStatus] ?? 'Disconnected'}
          </span>
        </div>

        <button className={styles.settingsBtn} onClick={() => setSettingsOpen(true)} title="Settings" data-testid="settings-button">
          ⚙
        </button>
      </div>

      {settingsOpen && (
        <SettingsDialog open={settingsOpen} onClose={() => setSettingsOpen(false)} />
      )}
    </>
  );
}
