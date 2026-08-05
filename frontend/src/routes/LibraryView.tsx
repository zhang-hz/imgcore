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

export interface LibraryViewProps {
  /** F07：Ctrl+B 折叠 Filmstrip（App 提升状态） */
  filmstripCollapsed?: boolean;
  onToggleFilmstrip?: () => void;
}

export function LibraryView({ filmstripCollapsed, onToggleFilmstrip }: LibraryViewProps) {
  const styles = useStyles();

  return (
    <div className={styles.container} data-testid="library-view">
      <ResizablePanel
        side="left"
        defaultSize={272}
        minSize={180}
        maxSize={400}
        storageKey="filmstrip-width"
        collapsed={filmstripCollapsed}
        onToggleCollapse={onToggleFilmstrip}
      >
        <FilmstripPanel />
      </ResizablePanel>
      <GalleryGrid />
      <ResizablePanel side="right" defaultSize={320} minSize={240} maxSize={480} storageKey="info-width">
        <InfoPanel />
      </ResizablePanel>
    </div>
  );
}
