import { makeStyles } from '@fluentui/react-components';
import { ResizablePanel } from '../components/layout/ResizablePanel';
import { FilmstripPanel } from '../components/filmstrip/FilmstripPanel';
import { GalleryGrid } from '../components/gallery/GalleryGrid';

const useStyles = makeStyles({
  container: {
    flex: 1,
    display: 'flex',
    overflow: 'hidden',
  },
  infoPlaceholder: {
    padding: '20px',
    color: 'var(--neutralFg3)',
    fontSize: 'var(--fontSizeBody1)',
  },
});

export function LibraryView() {
  const styles = useStyles();

  return (
    <div className={styles.container}>
      <ResizablePanel side="left" defaultSize={272} minSize={180} maxSize={400} storageKey="filmstrip-width">
        <FilmstripPanel />
      </ResizablePanel>
      <GalleryGrid />
      <ResizablePanel side="right" defaultSize={320} minSize={240} maxSize={480} storageKey="info-width">
        <div className={styles.infoPlaceholder}>
          Info panel coming in Plan B
        </div>
      </ResizablePanel>
    </div>
  );
}
