import { makeStyles, tokens, Tag, TagGroup, Input } from '@fluentui/react-components';
import { Dismiss12Regular } from '@fluentui/react-icons';
import type { FunctionComponent } from 'react';
import { useFilmstripStore } from '../../stores/useFilmstripStore';
import type { FilterMode } from '../../stores/useFilmstripStore';

const useStyles = makeStyles({
  root: {
    display: 'flex',
    flexDirection: 'column',
    padding: `0 ${tokens.spacingHorizontalS}`,
    gap: tokens.spacingVerticalXS,
    borderBottom: `1px solid ${tokens.colorNeutralStroke1}`,
    paddingTop: tokens.spacingVerticalXS,
    paddingBottom: tokens.spacingVerticalXS,
    flexShrink: 0,
  },
  tags: {
    display: 'flex',
    gap: tokens.spacingHorizontalXS,
    flexWrap: 'wrap',
  },
  search: {
    width: '100%',
  },
});

const FILTERS: { value: FilterMode; label: string }[] = [
  { value: 'all', label: 'All' },
  { value: 'starred', label: 'Starred' },
  { value: 'recent', label: 'Recent' },
];

export const FilterBar: FunctionComponent = () => {
  const styles = useStyles();
  const filterMode = useFilmstripStore((s) => s.filterMode);
  const setFilterMode = useFilmstripStore((s) => s.setFilterMode);
  const searchQuery = useFilmstripStore((s) => s.searchQuery);
  const setSearchQuery = useFilmstripStore((s) => s.setSearchQuery);

  return (
    <div className={styles.root}>
      <div className={styles.tags}>
        <TagGroup>
          {FILTERS.map((f) => (
            <Tag
              key={f.value}
              size="small"
              appearance={filterMode === f.value ? 'filled' : 'outline'}
              onClick={() => setFilterMode(f.value)}
              style={{ cursor: 'pointer' }}
            >
              {f.label}
              {filterMode === f.value && (
                <Dismiss12Regular
                  onClick={(e) => { e.stopPropagation(); setFilterMode('all'); }}
                />
              )}
            </Tag>
          ))}
        </TagGroup>
      </div>
      <Input
        className={styles.search}
        size="small"
        placeholder="Search files..."
        value={searchQuery}
        onChange={(_e) => setSearchQuery((_e.target as HTMLInputElement).value)}
      />
    </div>
  );
};
