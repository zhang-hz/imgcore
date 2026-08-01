import { makeStyles } from '@fluentui/react-components';
import type { FunctionComponent } from 'react';
import { LogView } from '../log/LogView';

// 兼容包装：保留 data-testid="batch-log"（既有 E2E spec 依赖），
// 实际渲染统一日志组件 LogView（数据源为 useLogStore）。
const useStyles = makeStyles({
  root: {
    display: 'flex',
    flexDirection: 'column',
    overflow: 'hidden',
    flex: 1,
    minHeight: 0,
  },
});

export const BatchLog: FunctionComponent = () => {
  const styles = useStyles();
  return (
    <div className={styles.root} data-testid="batch-log">
      <LogView />
    </div>
  );
};
