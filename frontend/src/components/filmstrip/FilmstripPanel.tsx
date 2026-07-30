import { makeStyles, tokens } from '@fluentui/react-components';
import type { FunctionComponent } from 'react';
import { FilmstripToolbar } from './FilmstripToolbar';
import { FilterBar } from './FilterBar';
import { ImageList } from './ImageList';
import { MultiSelectBar } from './MultiSelectBar';
import { SortBar } from './SortBar';
import { GroupChips } from './GroupChips';

const useStyles = makeStyles({
  root: {
    display: 'flex',
    flexDirection: 'column',
    height: '100%',
    overflow: 'hidden',
    background: tokens.colorNeutralBackground1,
  },
});

export const FilmstripPanel: FunctionComponent = () => {
  const styles = useStyles();

  return (
    <div className={styles.root} data-testid="filmstrip-panel">
      <FilmstripToolbar />
      <FilterBar />
      <SortBar />
      <GroupChips />
      <MultiSelectBar />
      <ImageList />
    </div>
  );
};
