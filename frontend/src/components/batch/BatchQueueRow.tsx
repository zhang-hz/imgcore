import { makeStyles, mergeClasses, tokens, Text, ProgressBar } from '@fluentui/react-components';
import type { FunctionComponent } from 'react';
import type { BatchItem, BatchItemState } from '../../types/batch';
import { formatDuration } from '../../utils/format';
import { StatusDot } from '../common/StatusDot';
import type { StatusDotVariant } from '../common/StatusDot';

const useStyles = makeStyles({
  root: {
    display: 'flex',
    alignItems: 'center',
    padding: `${tokens.spacingVerticalS} ${tokens.spacingHorizontalM}`,
    gap: tokens.spacingHorizontalS,
    borderBottom: `1px solid ${tokens.colorNeutralStroke2}`,
    minHeight: '40px',
    fontSize: tokens.fontSizeBase200,
    transition: 'background-color 100ms ease',
  },
  queued: {},
  processing: {
    backgroundColor: tokens.colorNeutralBackground1Hover,
  },
  done: {
    opacity: 0.85,
  },
  failed: {
    backgroundColor: 'rgba(255, 69, 58, 0.05)',
  },
  cancelled: {
    opacity: 0.5,
  },
  icon: {
    flexShrink: 0,
  },
  info: {
    flex: 1,
    display: 'flex',
    flexDirection: 'column',
    gap: tokens.spacingVerticalXXS,
    overflow: 'hidden',
  },
  fileName: {
    overflow: 'hidden',
    textOverflow: 'ellipsis',
    whiteSpace: 'nowrap',
    fontWeight: tokens.fontWeightMedium,
  },
  meta: {
    fontSize: tokens.fontSizeBase100,
    color: tokens.colorNeutralForeground2,
  },
  error: {
    fontSize: tokens.fontSizeBase100,
    color: 'var(--color-error)',
    overflow: 'hidden',
    textOverflow: 'ellipsis',
    whiteSpace: 'nowrap',
  },
  progress: {
    width: '100%',
  },
});

const STATE_DOT: Record<BatchItemState, StatusDotVariant> = {
  queued: 'idle',
  processing: 'processing',
  done: 'success',
  failed: 'error',
  cancelled: 'idle',
};

export interface BatchQueueRowProps {
  item: BatchItem;
}

export const BatchQueueRow: FunctionComponent<BatchQueueRowProps> = ({ item }) => {
  const styles = useStyles();

  const stateClass = styles[item.state] ?? styles.queued;

  const formatMeta = () => {
    const parts: string[] = [];
    if (item.startedAt && item.completedAt) {
      parts.push(formatDuration(item.completedAt - item.startedAt));
    }
    if (item.outputPath) {
      parts.push(item.outputPath.split('/').pop() ?? '');
    }
    return parts.join(' • ');
  };

  return (
    <div className={mergeClasses(styles.root, stateClass)}>
      <StatusDot variant={STATE_DOT[item.state]} />
      <div className={styles.info}>
        <Text className={styles.fileName}>{item.fileName}</Text>
        {item.state === 'processing' && item.progress !== undefined && (
          <ProgressBar
            className={styles.progress}
            value={item.progress}
            max={100}
            thickness="medium"
          />
        )}
        {item.error && <Text className={styles.error}>{item.error}</Text>}
        {!item.error && <Text className={styles.meta}>{formatMeta()}</Text>}
      </div>
    </div>
  );
};
