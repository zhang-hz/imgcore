import { makeStyles, tokens, Text } from '@fluentui/react-components';
import type { FunctionComponent } from 'react';
import { useRef, useEffect, useState } from 'react';
import { useBatchStore } from '../../stores/useBatchStore';

const useStyles = makeStyles({
  root: {
    display: 'flex',
    flexDirection: 'column',
    overflow: 'hidden',
  },
  header: {
    fontSize: tokens.fontSizeBase200,
    fontWeight: tokens.fontWeightSemibold,
    color: tokens.colorNeutralForeground2,
    marginBottom: '4px',
  },
  timeline: {
    position: 'relative',
    flex: 1,
    overflow: 'auto',
    maxHeight: '200px',
  },
  timelineLine: {
    position: 'absolute',
    left: '7px',
    top: '0',
    bottom: '0',
    width: '1px',
    backgroundColor: 'var(--neutralStroke1)',
  },
  entry: {
    display: 'flex',
    alignItems: 'flex-start',
    gap: tokens.spacingHorizontalS,
    padding: `2px ${tokens.spacingHorizontalS}`,
    position: 'relative',
    lineHeight: 1.6,
  },
  dot: {
    width: '7px',
    height: '7px',
    borderRadius: '50%',
    flexShrink: 0,
    marginTop: '5px',
    position: 'relative',
    zIndex: 1,
  },
  timestamp: {
    fontSize: '8px',
    fontFamily: 'monospace',
    color: tokens.colorNeutralForeground3,
    minWidth: '48px',
    flexShrink: 0,
    marginTop: '1px',
  },
  message: {
    fontSize: '9px',
    color: tokens.colorNeutralForeground1,
    overflow: 'hidden',
    textOverflow: 'ellipsis',
    whiteSpace: 'nowrap',
  },
  emptyState: {
    display: 'flex',
    alignItems: 'center',
    justifyContent: 'center',
    height: '100%',
    color: tokens.colorNeutralForeground2,
    fontSize: tokens.fontSizeBase100,
    padding: tokens.spacingVerticalL,
  },
});

export const BatchLog: FunctionComponent = () => {
  const styles = useStyles();
  const logs = useBatchStore((s) => s.logs);
  const [logLevel, setLogLevel] = useState<'all' | 'info' | 'success' | 'error'>('all');
  const filteredLogs = logLevel === 'all' ? logs : logs.filter(l => l.level === logLevel);
  const listRef = useRef<HTMLDivElement>(null);

  useEffect(() => {
    if (listRef.current) {
      listRef.current.scrollTop = listRef.current.scrollHeight;
    }
  }, [logs.length]);

  const fmtTime = (ts: number): string => {
    const d = new Date(ts);
    const h = d.getHours().toString().padStart(2, '0');
    const m = d.getMinutes().toString().padStart(2, '0');
    const s = d.getSeconds().toString().padStart(2, '0');
    return `${h}:${m}:${s}`;
  };

  return (
    <div className={styles.root} data-testid="batch-log">
      <Text className={styles.header}>
        LOG
        <select
          value={logLevel}
          onChange={(e) => setLogLevel(e.target.value as any)}
          data-testid="log-level-filter"
          style={{ fontSize: '10px', padding: '2px 4px', marginLeft: '8px' }}
        >
          <option value="all">All</option>
          <option value="info">Info</option>
          <option value="success">Success</option>
          <option value="error">Error</option>
        </select>
      </Text>
      <div ref={listRef} className={styles.timeline}>
        <div className={styles.timelineLine} />
        {filteredLogs.length === 0 ? (
          <div className={styles.emptyState}>
            <Text>No log entries yet</Text>
          </div>
        ) : (
          filteredLogs.map((entry, idx) => {
            const dotColor = entry.level === 'success' ? 'var(--successFg)' : entry.level === 'error' ? 'var(--dangerFg)' : undefined;
            return (
              <div key={idx} className={styles.entry}>
                <span className={styles.dot} style={{ backgroundColor: dotColor }} />
                <span className={styles.timestamp}>{fmtTime(entry.timestamp)}</span>
                <span className={styles.message}>{entry.message}</span>
              </div>
            );
          })
        )}
      </div>
    </div>
  );
};
