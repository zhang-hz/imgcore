import { makeStyles, tokens, Spinner } from '@fluentui/react-components';
import type { FunctionComponent } from 'react';
import { useBatchStore } from '../../stores/useBatchStore';
import { BatchQueueRow } from './BatchQueueRow';
import { EmptyState } from '../common/EmptyState';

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
  list: {
    flex: 1,
    overflow: 'auto',
  },
});

export const BatchQueue: FunctionComponent = () => {
  const styles = useStyles();
  const queue = useBatchStore((s) => s.queue);
  const isLoading = useBatchStore((s) => s.isLoading);
  const error = useBatchStore((s) => s.error);

  // 注：imgcore:send-to-batch 监听已移除（E2E task-11-part2 实测：事件在
  // BatchView 挂载前派发即丢失，批处理永不启动）。启动职责已移至
  // useAppStore.sendToBatch 直接调用 startBatchV2（见该处修复注释）。
  return (
    <div className={styles.root} data-testid="batch-queue">
      <div className={styles.header}>
        <span>QUEUE &middot; {queue.length} files</span>
      </div>
      <div className={styles.list}>
        {error && queue.length === 0 ? (
          <div className={styles.root} data-testid="batch-queue-error">
            <span>{error}</span>
          </div>
        ) : isLoading && queue.length === 0 ? (
          <div className={styles.root} data-testid="batch-queue-loading">
            <Spinner size="small" />
            <span>Loading queue...</span>
          </div>
        ) : queue.length === 0 ? (
          <div data-testid="batch-queue-empty">
            <EmptyState
              title="No files in batch queue"
              description="Select files from the library and send them to batch processing"
            />
          </div>
        ) : (
          queue.map((item) => (
            <BatchQueueRow key={item.file_id} item={item} />
          ))
        )}
      </div>
    </div>
  );
};
