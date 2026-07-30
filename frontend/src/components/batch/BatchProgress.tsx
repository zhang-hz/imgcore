import { makeStyles, tokens, Text, Button, mergeClasses } from '@fluentui/react-components';
import {
  Play24Regular,
  Pause24Regular,
  Square24Regular,
} from '@fluentui/react-icons';
import type { FunctionComponent } from 'react';
import { useBatchStore } from '../../stores/useBatchStore';

const useStyles = makeStyles({
  root: {
    display: 'flex',
    flexDirection: 'column',
    height: '100%',
    overflow: 'hidden',
  },
  header: {
    display: 'flex',
    alignItems: 'center',
    justifyContent: 'space-between',
    padding: `${tokens.spacingVerticalXS} ${tokens.spacingHorizontalM}`,
    borderBottom: `1px solid ${tokens.colorNeutralStroke2}`,
    fontSize: tokens.fontSizeBase200,
    fontWeight: tokens.fontWeightSemibold,
    color: tokens.colorNeutralForeground2,
    flexShrink: 0,
  },
  controls: {
    display: 'flex',
    gap: tokens.spacingHorizontalXS,
  },
  content: {
    flex: 1,
    display: 'flex',
    flexDirection: 'column',
    gap: tokens.spacingVerticalL,
    padding: tokens.spacingVerticalM,
    overflow: 'auto',
  },
  statGrid: {
    display: 'grid',
    gridTemplateColumns: 'repeat(4, 1fr)',
    gap: tokens.spacingHorizontalS,
  },
  statCard: {
    display: 'flex',
    flexDirection: 'column',
    alignItems: 'center',
    gap: '2px',
    padding: `${tokens.spacingVerticalS} ${tokens.spacingHorizontalXS}`,
    borderRadius: tokens.borderRadiusSmall,
    backgroundColor: 'var(--neutralBg1)',
  },
  statCount: {
    fontSize: '13px',
    fontWeight: tokens.fontWeightBold,
    lineHeight: 1.2,
  },
  statLabel: {
    fontSize: '7px',
    fontWeight: tokens.fontWeightSemibold,
    textTransform: 'uppercase',
    letterSpacing: '0.5px',
  },
  statCompleted: { color: 'var(--successFg)' },
  statProcessing: { color: 'var(--brandFg1)' },
  statFailed: { color: 'var(--dangerFg)' },
  statPending: { color: tokens.colorNeutralForeground3 },
  progressSection: {
    display: 'flex',
    flexDirection: 'column',
    gap: '4px',
  },
  totalProgressBar: {
    width: '100%',
    height: '5px',
    borderRadius: '3px',
    backgroundColor: tokens.colorNeutralStroke2,
    overflow: 'hidden',
  },
  totalProgressFill: {
    height: '100%',
    borderRadius: '3px',
    background: 'linear-gradient(90deg, var(--brandFg1), var(--successFg))',
    transition: 'width 0.5s ease',
  },
  timerInfo: {
    fontSize: tokens.fontSizeBase100,
    color: tokens.colorNeutralForeground2,
    fontFamily: 'monospace',
    textAlign: 'center',
  },
});

export const BatchProgress: FunctionComponent = () => {
  const styles = useStyles();
  const status = useBatchStore((s) => s.status);
  const queue = useBatchStore((s) => s.queue);
  const isRunning = useBatchStore((s) => s.isRunning);
  const isPaused = useBatchStore((s) => s.isPaused);
  const startBatchV2 = useBatchStore((s) => s.startBatchV2);
  const pauseBatchV2 = useBatchStore((s) => s.pauseBatchV2);
  const resumeBatch = useBatchStore((s) => s.resumeBatch);
  const cancelBatchV2 = useBatchStore((s) => s.cancelBatchV2);

  const total = status?.total ?? queue.length;
  const done = status?.done ?? 0;
  const success = status?.success ?? 0;
  const failed = status?.failed ?? 0;
  const processing = done - success - failed;
  const pending = total - done;
  const progress = total > 0 ? ((done / total) * 100) : 0;

  const fmtTimer = (sec: number): string => {
    const h = Math.floor(sec / 3600);
    const m = Math.floor((sec % 3600) / 60);
    const s = Math.floor(sec % 60);
    if (h > 0) return `${h.toString().padStart(2, '0')}:${m.toString().padStart(2, '0')}:${s.toString().padStart(2, '0')}`;
    return `${m.toString().padStart(2, '0')}:${s.toString().padStart(2, '0')}`;
  };

  const elapsedStr = status?.elapsed_sec !== undefined ? fmtTimer(status.elapsed_sec) : '--:--:--';
  const etaStr = status?.eta_sec !== undefined ? fmtTimer(status.eta_sec) : '--:--:--';

  const handleStart = () => {
    startBatchV2('default', queue.map((i) => i.file_id))
      .catch((err) => console.warn('[BatchProgress] start failed:', err));
  };

  const renderPlayBtn = () => {
    if (isRunning && !isPaused) {
      return (
        <Button
          icon={<Pause24Regular />}
          appearance="subtle"
          size="small"
          onClick={pauseBatchV2}
          aria-label="Pause"
        >
          Pause
        </Button>
      );
    }
    if (isPaused) {
      return (
        <Button
          icon={<Play24Regular />}
          appearance="subtle"
          size="small"
          onClick={resumeBatch}
          aria-label="Resume"
        >
          Resume
        </Button>
      );
    }
    return (
      <Button
        icon={<Play24Regular />}
        appearance="subtle"
        size="small"
        onClick={handleStart}
        disabled={total === 0}
        aria-label="Start"
        data-testid="batch-progress-start"
      >
        Start
      </Button>
    );
  };

  return (
    <div className={styles.root} data-testid="batch-progress">
      <div className={styles.header}>
        <span>PROGRESS</span>
        <div className={styles.controls}>
          {renderPlayBtn()}
          <Button
            icon={<Square24Regular />}
            appearance="subtle"
            size="small"
            onClick={cancelBatchV2}
            disabled={!isRunning && !isPaused}
            aria-label="Stop"
          >
            Stop
          </Button>
        </div>
      </div>
      <div className={styles.content}>
        <div className={styles.statGrid}>
          <div className={styles.statCard}>
            <Text className={mergeClasses(styles.statCount, styles.statCompleted)}>{success}</Text>
            <Text className={mergeClasses(styles.statLabel, styles.statCompleted)}>Completed</Text>
          </div>
          <div className={styles.statCard}>
            <Text className={mergeClasses(styles.statCount, styles.statProcessing)}>{processing}</Text>
            <Text className={mergeClasses(styles.statLabel, styles.statProcessing)}>Processing</Text>
          </div>
          <div className={styles.statCard}>
            <Text className={mergeClasses(styles.statCount, styles.statFailed)}>{failed}</Text>
            <Text className={mergeClasses(styles.statLabel, styles.statFailed)}>Failed</Text>
          </div>
          <div className={styles.statCard}>
            <Text className={mergeClasses(styles.statCount, styles.statPending)}>{pending}</Text>
            <Text className={mergeClasses(styles.statLabel, styles.statPending)}>Pending</Text>
          </div>
        </div>
        <div className={styles.progressSection}>
          <div className={styles.totalProgressBar}>
            <div className={styles.totalProgressFill} style={{ width: `${Math.min(progress, 100)}%` }} />
          </div>
          <Text className={styles.timerInfo}>
            {done}/{total} files &middot; &#9201; {elapsedStr} &middot; ETA {etaStr}
          </Text>
        </div>
        {progress >= 100 && <div data-testid="batch-completed" style={{ display: 'none' }} />}
      </div>
    </div>
  );
};
