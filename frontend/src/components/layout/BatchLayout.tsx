import { makeStyles, tokens } from '@fluentui/react-components';
import type { FunctionComponent } from 'react';
import { BatchQueue } from '../batch/BatchQueue';
import { BatchControls } from '../batch/BatchControls';
import { BatchLog } from '../batch/BatchLog';
import { BatchProgress } from '../batch/BatchProgress';

const useStyles = makeStyles({
  root: {
    display: 'flex',
    flexDirection: 'row',
    flex: 1,
    overflow: 'hidden',
    minHeight: 0,
  },
  leftPanel: {
    flex: 1,
    display: 'flex',
    flexDirection: 'column',
    overflow: 'hidden',
    borderRight: `1px solid ${tokens.colorNeutralStroke1}`,
  },
  rightPanel: {
    width: '360px',
    flexShrink: 0,
    display: 'flex',
    flexDirection: 'column',
    overflow: 'hidden',
    backgroundColor: tokens.colorNeutralBackground1,
  },
  controlsSection: {
    padding: tokens.spacingVerticalM,
    borderBottom: `1px solid ${tokens.colorNeutralStroke1}`,
  },
  progressSection: {
    padding: tokens.spacingVerticalM,
    borderBottom: `1px solid ${tokens.colorNeutralStroke1}`,
  },
  queueSection: {
    flex: 1,
    overflow: 'auto',
    padding: tokens.spacingVerticalS,
  },
  logSection: {
    flex: 1,
    overflow: 'auto',
    padding: tokens.spacingVerticalS,
  },
});

export const BatchLayout: FunctionComponent = () => {
  const styles = useStyles();

  return (
    <div className={styles.root} data-testid="batch-layout">
      <div className={styles.leftPanel}>
        <div className={styles.controlsSection}>
          <BatchControls />
        </div>
        <div className={styles.progressSection}>
          <BatchProgress />
        </div>
        <div className={styles.queueSection}>
          <BatchQueue />
        </div>
      </div>
      <div className={styles.rightPanel}>
        <div className={styles.logSection}>
          <BatchLog />
        </div>
      </div>
    </div>
  );
};
