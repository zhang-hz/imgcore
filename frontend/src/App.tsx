import { makeStyles, tokens } from '@fluentui/react-components';
import { TitleBar } from './components/layout/TitleBar';
import { StatusBar } from './components/layout/StatusBar';
import { EditLayout } from './components/layout/EditLayout';
import { BatchLayout } from './components/layout/BatchLayout';
import { useAppStore } from './stores/useAppStore';

const useStyles = makeStyles({
  root: {
    display: 'flex',
    flexDirection: 'column',
    height: '100vh',
    width: '100vw',
    overflow: 'hidden',
    backgroundColor: tokens.colorNeutralBackground1,
    color: tokens.colorNeutralForeground1,
    fontFamily: tokens.fontFamilyBase,
  },
  main: {
    flex: 1,
    display: 'flex',
    flexDirection: 'column',
    overflow: 'hidden',
  },
});

export function App() {
  const styles = useStyles();
  const mode = useAppStore((s) => s.mode);

  return (
    <div className={styles.root}>
      <TitleBar />
      <div className={styles.main}>
        {mode === 'edit' ? <EditLayout /> : <BatchLayout />}
      </div>
      <StatusBar />
    </div>
  );
}
