import { makeStyles } from '@fluentui/react-components';
import { ResizablePanel } from '../components/layout/ResizablePanel';
import { FilmstripPanel } from '../components/filmstrip/FilmstripPanel';
import { GalleryGrid } from '../components/gallery/GalleryGrid';
import { InfoPanel } from '../components/info/InfoPanel';

const useStyles = makeStyles({
  container: {
    flex: 1,
    display: 'flex',
    overflow: 'hidden',
  },
});

export function LibraryView() {
  const styles = useStyles();

  return (
    <div className={styles.container} data-testid="library-view">
      <ResizablePanel side="left" defaultSize={272} minSize={180} maxSize={400} storageKey="filmstrip-width">
        <FilmstripPanel />
      </ResizablePanel>
      <GalleryGrid />
      <ResizablePanel side="right" defaultSize={320} minSize={240} maxSize={480} storageKey="info-width">
        <InfoPanel />
      </ResizablePanel>
    </div>
  );
}
