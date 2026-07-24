import { makeStyles, tokens, Text, ProgressBar } from '@fluentui/react-components';
import type { FunctionComponent } from 'react';
import { useBatchStore } from '../../stores/useBatchStore';

const useStyles = makeStyles({
  root: {
    display: 'flex',
    flexDirection: 'column',
    gap: tokens.spacingVerticalS,
  },
  statsRow: {
    display: 'flex',
    justifyContent: 'space-between',
    fontSize: tokens.fontSizeBase200,
  },
  statItem: {
    display: 'flex',
    flexDirection: 'column',
    alignItems: 'center',
    gap: tokens.spacingVerticalXXS,
  },
  statValue: {
    fontSize: tokens.fontSizeBase300,
    fontWeight: tokens.fontWeightSemibold,
  },
  statLabel: {
    fontSize: tokens.fontSizeBase100,
    color: tokens.colorNeutralForeground2,
  },
  progress: {
    width: '100%',
  },
  statusText: {
    fontSize: tokens.fontSizeBase100,
    color: tokens.colorNeutralForeground2,
    textAlign: 'center',
  },
});

export const BatchProgress: FunctionComponent = () => {
  const styles = useStyles();
  const activeJobId = useBatchStore((s) => s.activeJobId);
  const jobs = useBatchStore((s) => s.jobs);

  const job = activeJobId ? jobs[activeJobId] : null;
  if (!job) {
    return (
      <div className={styles.root}>
        <Text size={200} style={{ color: 'var(--color-text-secondary)' }}>
          No active batch job
        </Text>
      </div>
    );
  }

  const progress = job.totalItems > 0
    ? ((job.completedItems + job.failedItems) / job.totalItems) * 100
    : 0;

  return (
    <div className={styles.root}>
      <ProgressBar
        className={styles.progress}
        value={progress}
        max={100}
        thickness="large"
        color={job.failedItems > 0 ? 'warning' : 'brand'}
      />
      <div className={styles.statsRow}>
        <div className={styles.statItem}>
          <Text className={styles.statValue}>{job.completedItems}</Text>
          <Text className={styles.statLabel}>Done</Text>
        </div>
        <div className={styles.statItem}>
          <Text className={styles.statValue}>{job.failedItems}</Text>
          <Text className={styles.statLabel}>Failed</Text>
        </div>
        <div className={styles.statItem}>
          <Text className={styles.statValue}>{job.totalItems}</Text>
          <Text className={styles.statLabel}>Total</Text>
        </div>
        <div className={styles.statItem}>
          <Text className={styles.statValue}>{Math.round(progress)}%</Text>
          <Text className={styles.statLabel}>Progress</Text>
        </div>
      </div>
      <Text className={styles.statusText}>
        {job.state === 'running' ? 'Processing...' : job.state === 'completed' ? 'Completed' : job.state === 'cancelled' ? 'Cancelled' : 'Ready'}
      </Text>
    </div>
  );
};
