import { makeStyles } from '@fluentui/react-components';
import { ResizablePanel } from '../components/layout/ResizablePanel';
import { FilmstripPanel } from '../components/filmstrip/FilmstripPanel';

const useStyles = makeStyles({
  container: {
    flex: 1,
    display: 'flex',
    overflow: 'hidden',
  },
  center: {
    flex: 1,
    display: 'flex',
    alignItems: 'center',
    justifyContent: 'center',
    color: '#6e6e6e',
    fontSize: '12px',
  },
});

export function LibraryView() {
  const styles = useStyles();

  return (
    <div className={styles.container}>
      <ResizablePanel side="left" defaultSize={272} minSize={180} maxSize={400} storageKey="filmstrip-width">
        <FilmstripPanel />
      </ResizablePanel>
      <div className={styles.center}>
        Gallery view coming in Plan B
      </div>
      <ResizablePanel side="right" defaultSize={320} minSize={240} maxSize={480} storageKey="info-width">
        <div style={{ padding: '20px', color: '#6e6e6e', fontSize: '12px' }}>
          Info panel coming in Plan B
        </div>
      </ResizablePanel>
    </div>
  );
}
