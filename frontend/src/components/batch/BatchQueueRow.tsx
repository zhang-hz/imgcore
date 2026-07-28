import { makeStyles, mergeClasses, tokens, Text, Button } from '@fluentui/react-components';
import { ArrowSync24Regular } from '@fluentui/react-icons';
import type { FunctionComponent } from 'react';
import type { BatchItemStatus } from '../../types/api';
import { useBatchStore } from '../../stores/useBatchStore';

const useStyles = makeStyles({
  root: {
    display: 'flex',
    alignItems: 'center',
    padding: `${tokens.spacingVerticalS} ${tokens.spacingHorizontalM}`,
    gap: tokens.spacingHorizontalS,
    borderBottom: `1px solid ${tokens.colorNeutralStroke2}`,
    minHeight: '36px',
    fontSize: tokens.fontSizeBase200,
    transition: 'background-color 100ms ease',
  },
  processing: {
    borderLeft: `3px solid #479ef5`,
    backgroundColor: 'rgba(71,158,245,0.06)',
  },
  success: {
    opacity: 0.85,
  },
  error: {
    backgroundColor: 'rgba(255, 69, 58, 0.04)',
  },
  statusDot: {
    width: '8px',
    height: '8px',
    borderRadius: '50%',
    flexShrink: 0,
  },
  dotPending: {
    backgroundColor: tokens.colorNeutralForeground3,
  },
  dotProcessing: {
    backgroundColor: '#479ef5',
    animationName: {
      '0%, 100%': { opacity: 1, transform: 'scale(1)' },
      '50%': { opacity: 0.5, transform: 'scale(0.8)' },
    },
    animationDuration: '1.5s',
    animationTimingFunction: 'ease-in-out',
    animationIterationCount: 'infinite',
  },
  dotSuccess: {
    backgroundColor: '#54b054',
  },
  dotError: {
    backgroundColor: '#ff453a',
  },
  info: {
    flex: 1,
    display: 'flex',
    flexDirection: 'column',
    gap: '2px',
    overflow: 'hidden',
    minWidth: 0,
  },
  fileName: {
    overflow: 'hidden',
    textOverflow: 'ellipsis',
    whiteSpace: 'nowrap',
    fontWeight: tokens.fontWeightMedium,
    fontSize: tokens.fontSizeBase200,
  },
  progressRow: {
    display: 'flex',
    alignItems: 'center',
    gap: tokens.spacingHorizontalXS,
  },
  progressBar: {
    width: '44px',
    height: '4px',
    borderRadius: '2px',
    backgroundColor: tokens.colorNeutralStroke2,
    overflow: 'hidden',
    flexShrink: 0,
  },
  progressFill: {
    height: '100%',
    borderRadius: '2px',
    transition: 'width 0.5s ease',
    backgroundColor: '#479ef5',
  },
  progressFillDone: {
    backgroundColor: '#54b054',
  },
  statusSymbol: {
    fontSize: tokens.fontSizeBase100,
    fontFamily: 'monospace',
    minWidth: '14px',
    textAlign: 'center',
    flexShrink: 0,
  },
  percentText: {
    color: '#479ef5',
  },
  checkText: {
    color: '#54b054',
  },
  crossText: {
    color: '#ff453a',
  },
  errorText: {
    fontSize: tokens.fontSizeBase100,
    color: '#ff453a',
    overflow: 'hidden',
    textOverflow: 'ellipsis',
    whiteSpace: 'nowrap',
  },
  retryBtn: {
    minWidth: 'unset',
    padding: '2px 4px',
    flexShrink: 0,
  },
});

export interface BatchQueueRowProps {
  item: BatchItemStatus;
}

export const BatchQueueRow: FunctionComponent<BatchQueueRowProps> = ({ item }) => {
  const styles = useStyles();
  const retryItems = useBatchStore((s) => s.retryItems);

  const isProcessing = item.status === 'processing';
  const isSuccess = item.status === 'success';
  const isError = item.status === 'error';
  const isPending = item.status === 'pending';

  const rootClass = mergeClasses(
    styles.root,
    isProcessing && styles.processing,
    isSuccess && styles.success,
    isError && styles.error,
  );

  const dotClass = mergeClasses(
    styles.statusDot,
    isPending && styles.dotPending,
    isProcessing && styles.dotProcessing,
    isSuccess && styles.dotSuccess,
    isError && styles.dotError,
  );

  const renderStatusSymbol = () => {
    if (isProcessing) {
      return <span className={mergeClasses(styles.statusSymbol, styles.percentText)}>{Math.round(item.progress)}%</span>;
    }
    if (isSuccess) {
      return <span className={mergeClasses(styles.statusSymbol, styles.checkText)}>&#10003;</span>;
    }
    if (isError) {
      return <span className={mergeClasses(styles.statusSymbol, styles.crossText)}>&#10007;</span>;
    }
    return <span className={styles.statusSymbol} style={{ color: tokens.colorNeutralForeground3 }}>&mdash;</span>;
  };

  const progressFillClass = mergeClasses(
    styles.progressFill,
    isSuccess && styles.progressFillDone,
  );

  return (
    <div className={rootClass} data-testid="batch-queue-row">
      <span className={dotClass} />
      <div className={styles.info}>
        <Text className={styles.fileName}>{item.file_name}</Text>
        {isPending && (
          <div className={styles.progressRow}>
            <div className={styles.progressBar}>
              <div className={styles.progressFill} style={{ width: '0%' }} />
            </div>
          </div>
        )}
        {(isProcessing || isSuccess) && (
          <div className={styles.progressRow}>
            <div className={styles.progressBar}>
              <div className={progressFillClass} style={{ width: `${item.progress}%` }} />
            </div>
          </div>
        )}
        {isError && item.error && (
          <Text className={styles.errorText}>{item.error}</Text>
        )}
      </div>
      {renderStatusSymbol()}
      {isError && (
        <Button
          className={styles.retryBtn}
          icon={<ArrowSync24Regular />}
          appearance="subtle"
          size="small"
          onClick={() => retryItems([item.file_id])}
          aria-label="Retry"
        />
      )}
    </div>
  );
};
