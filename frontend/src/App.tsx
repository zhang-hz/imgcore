import { makeStyles, tokens } from '@fluentui/react-components';
import { TitleBar } from './components/layout/TitleBar';
import { StatusBar } from './components/layout/StatusBar';
import { EditLayout } from './components/layout/EditLayout';
import { BatchLayout } from './components/layout/BatchLayout';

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
  // Placeholder: will be driven by useAppStore in T7
  const mode: 'edit' | 'batch' = 'edit';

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
