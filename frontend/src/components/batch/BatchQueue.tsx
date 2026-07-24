import { makeStyles, tokens, Text } from '@fluentui/react-components';
import type { FunctionComponent } from 'react';
import { useBatchStore } from '../../stores/useBatchStore';
import { BatchQueueRow } from './BatchQueueRow';

const useStyles = makeStyles({
  root: {
    display: 'flex',
    flexDirection: 'column',
    height: '100%',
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
  emptyState: {
    display: 'flex',
    flex: 1,
    alignItems: 'center',
    justifyContent: 'center',
    color: tokens.colorNeutralForeground2,
    fontSize: tokens.fontSizeBase200,
    padding: tokens.spacingVerticalXXL,
  },
});

export const BatchQueue: FunctionComponent = () => {
  const styles = useStyles();
  const activeJobId = useBatchStore((s) => s.activeJobId);
  const jobs = useBatchStore((s) => s.jobs);

  const activeJob = activeJobId ? jobs[activeJobId] : null;
  const items = activeJob?.items ?? [];

  return (
    <div className={styles.root}>
      <div className={styles.header}>
        <span>Queue</span>
        {activeJob && <span>{items.length} items</span>}
      </div>
      <div className={styles.list}>
        {items.length === 0 ? (
          <div className={styles.emptyState}>
            <Text>No items in queue. Add files and run a batch.</Text>
          </div>
        ) : (
          items.map((item) => (
            <BatchQueueRow key={item.id} item={item} />
          ))
        )}
      </div>
    </div>
  );
};
