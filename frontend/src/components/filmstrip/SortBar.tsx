import { makeStyles, tokens, Select, Button } from '@fluentui/react-components';
import { ArrowUp20Regular, ArrowDown20Regular } from '@fluentui/react-icons';
import type { FunctionComponent } from 'react';
import { useFilmstripStore } from '../../stores/useFilmstripStore';
import type { SortMode } from '../../types/image';

const useStyles = makeStyles({
  root: {
    display: 'flex',
    alignItems: 'center',
    padding: `0 ${tokens.spacingHorizontalS}`,
    gap: tokens.spacingHorizontalS,
    borderBottom: `1px solid ${tokens.colorNeutralStroke1}`,
    minHeight: '28px',
    flexShrink: 0,
  },
  select: {
    flex: 1,
    '& select': {
      fontSize: tokens.fontSizeBase100,
    },
  },
});

const SORT_OPTIONS: { value: SortMode; label: string }[] = [
  { value: 'name', label: 'Name' },
  { value: 'date', label: 'Date' },
  { value: 'size', label: 'Size' },
  { value: 'type', label: 'Type' },
];

export const SortBar: FunctionComponent = () => {
  const styles = useStyles();
  const sortMode = useFilmstripStore((s) => s.sortMode);
  const sortDirection = useFilmstripStore((s) => s.sortDirection);
  const setSortMode = useFilmstripStore((s) => s.setSortMode);
  const toggleSortDirection = useFilmstripStore((s) => s.toggleSortDirection);

  return (
    <div className={styles.root} data-testid="sort-bar">
      <Select
        className={styles.select}
        size="small"
        value={sortMode}
        onChange={(_e, data) => setSortMode(data.value as SortMode)}
      >
        {SORT_OPTIONS.map((opt) => (
          <option key={opt.value} value={opt.value}>
            {opt.label}
          </option>
        ))}
      </Select>
      <Button
        size="small"
        icon={sortDirection === 'asc' ? <ArrowUp20Regular /> : <ArrowDown20Regular />}
        onClick={toggleSortDirection}
        title={`Sort ${sortDirection === 'asc' ? 'descending' : 'ascending'}`}
      />
    </div>
  );
};
