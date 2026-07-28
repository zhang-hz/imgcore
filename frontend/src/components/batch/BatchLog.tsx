import { makeStyles, tokens, Text } from '@fluentui/react-components';
import type { FunctionComponent } from 'react';
import { useRef, useEffect } from 'react';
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
  dotInfo: {
    backgroundColor: tokens.colorNeutralForeground3,
  },
  dotSuccess: {
    backgroundColor: 'var(--successFg)',
  },
  dotError: {
    backgroundColor: 'var(--dangerFg)',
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

const LEVEL_DOT: Record<string, string> = {
  info: 'dotInfo',
  success: 'dotSuccess',
  error: 'dotError',
};

export const BatchLog: FunctionComponent = () => {
  const styles = useStyles();
  const logs = useBatchStore((s) => s.logs);
  const listRef = useRef<HTMLDivElement>(null);

  useEffect(() => {
    if (listRef.current) {
      listRef.current.scrollTop = listRef.current.scrollHeight;
    }
  }, [logs.length]);

  const formatTime = (ts: number): string => {
    const d = new Date(ts);
    return `${d.getHours().toString().padStart(2, '0')}:${d.getMinutes().toString().padStart(2, '0')}`;
  };

  return (
    <div className={styles.root} data-testid="batch-log">
      <Text className={styles.header}>LOG</Text>
      <div ref={listRef} className={styles.timeline}>
        <div className={styles.timelineLine} />
        {logs.length === 0 ? (
          <div className={styles.emptyState}>
            <Text>No log entries yet</Text>
          </div>
        ) : (
          logs.map((entry, idx) => {
                      const dotVariant = LEVEL_DOT[entry.level] ?? 'dotInfo';
            const dotColor = dotVariant === 'dotSuccess' ? 'var(--successFg)' : dotVariant === 'dotError' ? 'var(--dangerFg)' : undefined;
            return (
              <div key={idx} className={styles.entry}>
                <span className={styles.dot} style={{ backgroundColor: dotColor }} />
                <span className={styles.timestamp}>{formatTime(entry.timestamp)}</span>
                <span className={styles.message}>{entry.message}</span>
              </div>
            );
          })
        )}
      </div>
    </div>
  );
};
