import { makeStyles, tokens, Text } from '@fluentui/react-components';
import type { FunctionComponent } from 'react';
import { useRef, useEffect } from 'react';
import { useBatchStore } from '../../stores/useBatchStore';
import { StatusDot } from '../common/StatusDot';
import type { StatusDotVariant } from '../common/StatusDot';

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
    fontFamily: 'monospace',
    fontSize: tokens.fontSizeBase100,
    padding: tokens.spacingVerticalXS,
  },
  entry: {
    display: 'flex',
    alignItems: 'flex-start',
    gap: tokens.spacingHorizontalXS,
    padding: `1px ${tokens.spacingHorizontalS}`,
    lineHeight: '1.6',
  },
  timestamp: {
    color: tokens.colorNeutralForeground3,
    flexShrink: 0,
    minWidth: '70px',
  },
  message: {
    color: tokens.colorNeutralForeground1,
    overflow: 'hidden',
    textOverflow: 'ellipsis',
    whiteSpace: 'nowrap',
  },
  messageError: {
    color: 'var(--color-error)',
  },
  messageWarn: {
    color: 'var(--color-warning)',
  },
  emptyState: {
    display: 'flex',
    alignItems: 'center',
    justifyContent: 'center',
    height: '100%',
    color: tokens.colorNeutralForeground2,
    fontSize: tokens.fontSizeBase200,
  },
});

const LEVEL_DOT: Record<string, StatusDotVariant> = {
  info: 'info',
  warn: 'warning',
  error: 'error',
};

export const BatchLog: FunctionComponent = () => {
  const styles = useStyles();
  const logEntries = useBatchStore((s) => s.logEntries);
  const listRef = useRef<HTMLDivElement>(null);

  useEffect(() => {
    if (listRef.current) {
      listRef.current.scrollTop = listRef.current.scrollHeight;
    }
  }, [logEntries.length]);

  const formatTime = (ts: number): string => {
    const d = new Date(ts);
    return `${d.getHours().toString().padStart(2, '0')}:${d.getMinutes().toString().padStart(2, '0')}:${d.getSeconds().toString().padStart(2, '0')}`;
  };

  if (logEntries.length === 0) {
    return (
      <div className={styles.root}>
        <div className={styles.header}>
          <span>Log</span>
        </div>
        <div className={styles.emptyState}>
          <Text>No log entries</Text>
        </div>
      </div>
    );
  }

  return (
    <div className={styles.root}>
      <div className={styles.header}>
        <span>Log</span>
        <span>{logEntries.length} entries</span>
      </div>
      <div ref={listRef} className={styles.list}>
        {logEntries.map((entry) => (
          <div key={entry.id} className={styles.entry}>
            <StatusDot variant={LEVEL_DOT[entry.level] ?? 'info'} />
            <span className={styles.timestamp}>{formatTime(entry.timestamp)}</span>
            <span
              className={
                entry.level === 'error'
                  ? styles.messageError
                  : entry.level === 'warn'
                  ? styles.messageWarn
                  : styles.message
              }
            >
              {entry.message}
            </span>
          </div>
        ))}
      </div>
    </div>
  );
};
