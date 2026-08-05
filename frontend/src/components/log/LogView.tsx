import { makeStyles, tokens, Text } from '@fluentui/react-components';
import type { FunctionComponent } from 'react';
import { useRef, useEffect, useState } from 'react';
import { useLogStore } from '../../stores/useLogStore';
import type { LogLevel } from '../../types/log';

type LevelFilter = 'all' | LogLevel;
type SourceFilter = 'all' | 'frontend' | 'backend';

const useStyles = makeStyles({
  root: {
    display: 'flex',
    flexDirection: 'column',
    overflow: 'hidden',
    flex: 1,
    minHeight: 0,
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
    fontFamily: 'monospace',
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

const dotColorFor = (level: LogLevel): string | undefined => {
  switch (level) {
    case 'success': return 'var(--successFg)';
    case 'error': return 'var(--dangerFg)';
    case 'warn': return 'var(--warningFg)';
    default: return undefined;
  }
};

export const LogView: FunctionComponent = () => {
  const styles = useStyles();
  const logs = useLogStore((s) => s.logs);
  const [level, setLevel] = useState<LevelFilter>('all');
  const [source, setSource] = useState<SourceFilter>('all');
  const filteredLogs = logs.filter(
    (l) => (level === 'all' || l.level === level) &&
           (source === 'all' || l.source === source),
  );
  const listRef = useRef<HTMLDivElement>(null);

  // 自动滚动到底部。
  // F01：依赖 logs.length 在达到 1000 上限后（slice 截断）恒为 1000 不再变化，
  // 新日志到达永不触发——改用 filteredLogs 数组引用（store 每次追加都是新数组）
  useEffect(() => {
    if (listRef.current) {
      listRef.current.scrollTop = listRef.current.scrollHeight;
    }
  }, [filteredLogs]);

  const fmtTime = (ts: number): string => {
    const d = new Date(ts);
    const h = d.getHours().toString().padStart(2, '0');
    const m = d.getMinutes().toString().padStart(2, '0');
    const s = d.getSeconds().toString().padStart(2, '0');
    return `${h}:${m}:${s}`;
  };

  return (
    <div className={styles.root} data-testid="log-view">
      <Text className={styles.header}>
        LOG
        <select
          value={level}
          onChange={(e) => setLevel(e.target.value as LevelFilter)}
          data-testid="log-level-filter"
          style={{ fontSize: '10px', padding: '2px 4px', marginLeft: '8px' }}
        >
          <option value="all">All</option>
          <option value="info">Info</option>
          <option value="success">Success</option>
          <option value="warn">Warn</option>
          <option value="error">Error</option>
        </select>
        <select
          value={source}
          onChange={(e) => setSource(e.target.value as SourceFilter)}
          data-testid="log-source-filter"
          style={{ fontSize: '10px', padding: '2px 4px', marginLeft: '8px' }}
        >
          <option value="all">All</option>
          <option value="frontend">Frontend</option>
          <option value="backend">Backend</option>
        </select>
      </Text>
      <div ref={listRef} className={styles.timeline}>
        <div className={styles.timelineLine} />
        {filteredLogs.length === 0 ? (
          <div className={styles.emptyState}>
            <Text>No log entries yet</Text>
          </div>
        ) : (
          filteredLogs.map((entry, idx) => (
            <div
              key={idx}
              className={styles.entry}
              data-testid="log-entry"
              data-code={entry.code}
              data-level={entry.level}
              data-source={entry.source}
            >
              <span className={styles.dot} style={{ backgroundColor: dotColorFor(entry.level) }} />
              <span className={styles.message}>
                {fmtTime(entry.ts)} [{entry.source}] [{entry.level}] {entry.code}: {entry.message}
              </span>
            </div>
          ))
        )}
      </div>
    </div>
  );
};
