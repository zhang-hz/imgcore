import { makeStyles, tokens } from '@fluentui/react-components';
import { useEffect } from 'react';
import { BatchQueue } from '../components/batch/BatchQueue';
import { BatchProgress } from '../components/batch/BatchProgress';
import { StageProgress } from '../components/batch/StageProgress';
import { BatchLog } from '../components/batch/BatchLog';
import { BatchControls } from '../components/batch/BatchControls';
import { useBatchStore } from '../stores/useBatchStore';

const useStyles = makeStyles({
  container: {
    flex: 1,
    display: 'flex',
    overflow: 'hidden',
    height: '100%',
  },
  leftPane: {
    width: '35%',
    minWidth: '240px',
    maxWidth: '400px',
    display: 'flex',
    flexDirection: 'column',
    borderRight: `1px solid ${tokens.colorNeutralStroke2}`,
    overflow: 'hidden',
  },
  centerPane: {
    flex: 1,
    display: 'flex',
    flexDirection: 'column',
    overflow: 'hidden',
    minWidth: 0,
  },
  rightPane: {
    width: '25%',
    minWidth: '200px',
    maxWidth: '300px',
    display: 'flex',
    flexDirection: 'column',
    borderLeft: `1px solid ${tokens.colorNeutralStroke2}`,
    overflow: 'hidden',
  },
  progressContent: {
    flex: 1,
    display: 'flex',
    flexDirection: 'column',
    gap: tokens.spacingVerticalM,
    padding: tokens.spacingVerticalM,
    overflow: 'auto',
  },
  divider: {
    height: '1px',
    backgroundColor: tokens.colorNeutralStroke2,
    margin: `${tokens.spacingVerticalS} 0`,
  },
});

export function BatchView() {
  const styles = useStyles();
  const loadStatus = useBatchStore((s) => s.loadStatus);
  const status = useBatchStore((s) => s.status);

  useEffect(() => {
    loadStatus();
    const interval = setInterval(() => loadStatus(), 5000);
    return () => clearInterval(interval);
  }, [loadStatus]);

  return (
    <div className={styles.container} data-testid="batch-view">
      <div className={styles.leftPane}>
        <BatchQueue />
      </div>
      <div className={styles.centerPane}>
        <BatchProgress />
        <div className={styles.progressContent}>
          {status?.stages && status.stages.length > 0 && (
            <>
              <StageProgress stages={status.stages} />
              <div className={styles.divider} />
            </>
          )}
          <BatchLog />
        </div>
      </div>
      <div className={styles.rightPane}>
        <BatchControls />
      </div>
    </div>
  );
}
