import { makeStyles, tokens, Toolbar, ToolbarButton } from '@fluentui/react-components';
import {
  Settings24Regular,
  ImageMultiple24Regular,
  Edit24Regular,
} from '@fluentui/react-icons';
import type { FunctionComponent } from 'react';
import { useAppStore } from '../../stores/useAppStore';

const useStyles = makeStyles({
  root: {
    display: 'flex',
    alignItems: 'center',
    height: 'var(--titlebar-height)',
    backgroundColor: tokens.colorNeutralBackground2,
    borderBottom: `1px solid ${tokens.colorNeutralStroke1}`,
    padding: `0 ${tokens.spacingHorizontalM}`,
    userSelect: 'none',
    WebkitAppRegion: 'drag',
    flexShrink: 0,
  },
  title: {
    fontSize: tokens.fontSizeBase200,
    fontWeight: tokens.fontWeightSemibold,
    color: tokens.colorNeutralForeground1,
    marginRight: tokens.spacingHorizontalL,
  },
  spacer: {
    flex: 1,
  },
  modeButton: {
    WebkitAppRegion: 'no-drag',
  },
  modeLabel: {
    fontSize: tokens.fontSizeBase200,
    color: tokens.colorNeutralForeground2,
    margin: `0 ${tokens.spacingHorizontalS}`,
  },
});

export const TitleBar: FunctionComponent = () => {
  const styles = useStyles();
  const mode = useAppStore((s) => s.mode);
  const setMode = useAppStore((s) => s.setMode);

  return (
    <div className={styles.root}>
      <span className={styles.title}>imgcore</span>
      <span className={styles.modeLabel}>{mode === 'edit' ? 'Edit' : 'Batch'}</span>
      <div className={styles.spacer} />
      <Toolbar>
        <ToolbarButton
          className={styles.modeButton}
          icon={mode === 'edit' ? <ImageMultiple24Regular /> : <Edit24Regular />}
          onClick={() => setMode(mode === 'edit' ? 'batch' : 'edit')}
          title={`Switch to ${mode === 'edit' ? 'Batch' : 'Edit'} mode`}
        />
        <ToolbarButton
          className={styles.modeButton}
          icon={<Settings24Regular />}
          onClick={() => {
            // Will be wired to SettingsDialog in T26
            const event = new CustomEvent('imgcore:open-settings');
            window.dispatchEvent(event);
          }}
          title="Settings"
        />
      </Toolbar>
    </div>
  );
};
