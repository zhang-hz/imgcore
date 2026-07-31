import { makeStyles, tokens, Spinner } from '@fluentui/react-components';
import { useEffect } from 'react';
import type { FunctionComponent } from 'react';
import { usePipelineStore } from '../../stores/usePipelineStore';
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

  // Listen for imgcore:send-to-batch events from the app store
  useEffect(() => {
    const handler = (e: CustomEvent<{ fileIds: string[] }>) => {
      if (e.detail?.fileIds) {
        const startBatchV2 = useBatchStore.getState().startBatchV2;
        // T4b：preset_id 契约修正（无 preset → 空串 → 后端 nil-UUID 派生）
        const presetId = usePipelineStore.getState().pipelineId ?? '';
        startBatchV2(presetId, e.detail.fileIds).catch(() => {
          // error handling via toast
        });
      }
    };
    window.addEventListener('imgcore:send-to-batch', handler as EventListener);
    return () => window.removeEventListener('imgcore:send-to-batch', handler as EventListener);
  }, []);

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
