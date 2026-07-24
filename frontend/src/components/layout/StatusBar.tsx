import { makeStyles, tokens } from '@fluentui/react-components';
import type { FunctionComponent } from 'react';
import { useAppStore } from '../../stores/useAppStore';

const useStyles = makeStyles({
  root: {
    display: 'flex',
    alignItems: 'center',
    height: 'var(--statusbar-height)',
    backgroundColor: tokens.colorNeutralBackground2,
    borderTop: `1px solid ${tokens.colorNeutralStroke1}`,
    padding: `0 ${tokens.spacingHorizontalM}`,
    fontSize: tokens.fontSizeBase100,
    color: tokens.colorNeutralForeground2,
    flexShrink: 0,
    gap: tokens.spacingHorizontalL,
  },
  section: {
    display: 'flex',
    alignItems: 'center',
    gap: tokens.spacingHorizontalS,
  },
  spacer: {
    flex: 1,
  },
  dirty: {
    color: tokens.colorPaletteYellowForeground1,
  },
});

export const StatusBar: FunctionComponent = () => {
  const styles = useStyles();
  const mode = useAppStore((s) => s.mode);
  const isDirty = useAppStore((s) => s.isDirty);
  const activeFileId = useAppStore((s) => s.activeFileId);
  const librarySize = useAppStore((s) => s.library.length);

  return (
    <div className={styles.root}>
      <div className={styles.section}>
        <span>{librarySize} files</span>
      </div>
      {activeFileId && (
        <div className={styles.section}>
          <span>Active: {activeFileId.slice(0, 8)}</span>
        </div>
      )}
      <div className={styles.spacer} />
      <div className={styles.section}>
        {isDirty && <span className={styles.dirty}>Unsaved changes</span>}
      </div>
      <div className={styles.section}>
        <span>Mode: {mode === 'edit' ? 'Edit' : 'Batch'}</span>
      </div>
    </div>
  );
};
