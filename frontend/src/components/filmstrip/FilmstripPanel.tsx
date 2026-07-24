import { makeStyles, tokens } from '@fluentui/react-components';
import type { FunctionComponent } from 'react';
import { useAppStore } from '../../stores/useAppStore';
import { useFilmstripStore } from '../../stores/useFilmstripStore';
import { FilmstripToolbar } from './FilmstripToolbar';
import { SortBar } from './SortBar';
import { FilterBar } from './FilterBar';
import { ImageCard } from './ImageCard';
import { FilmstripEmptyState } from './EmptyState';

const useStyles = makeStyles({
  root: {
    display: 'flex',
    flexDirection: 'column',
    height: '100%',
    overflow: 'hidden',
  },
  grid: {
    flex: 1,
    overflow: 'auto',
    display: 'grid',
    gridTemplateColumns: 'repeat(auto-fill, minmax(80px, 1fr))',
    gap: tokens.spacingVerticalXS,
    padding: tokens.spacingHorizontalS,
    alignContent: 'start',
  },
});

export const FilmstripPanel: FunctionComponent = () => {
  const styles = useStyles();
  const library = useAppStore((s) => s.library);
  const activeFileId = useAppStore((s) => s.activeFileId);
  const setActiveFileId = useAppStore((s) => s.setActiveFileId);
  const thumbnails = useFilmstripStore((s) => s.thumbnails);

  if (library.length === 0) {
    return (
      <div className={styles.root}>
        <FilmstripToolbar />
        <FilmstripEmptyState />
      </div>
    );
  }

  return (
    <div className={styles.root}>
      <FilmstripToolbar />
      <SortBar />
      <FilterBar />
      <div className={styles.grid}>
        {library.map((file) => (
          <ImageCard
            key={file.id}
            file={file}
            isSelected={file.id === activeFileId}
            thumbnailUrl={thumbnails[file.id]}
            onClick={() => setActiveFileId(file.id)}
          />
        ))}
      </div>
    </div>
  );
};
