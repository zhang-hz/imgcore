import { makeStyles, tokens, Button, Text } from '@fluentui/react-components';
import { SelectAllOff24Regular, Delete24Regular } from '@fluentui/react-icons';
import type { FunctionComponent } from 'react';
import { useFilmstripStore } from '../../stores/useFilmstripStore';

const useStyles = makeStyles({
  root: {
    display: 'flex',
    alignItems: 'center',
    padding: `0 ${tokens.spacingHorizontalS}`,
    gap: tokens.spacingHorizontalS,
    borderBottom: `1px solid ${tokens.colorNeutralStroke1}`,
    minHeight: '28px',
    backgroundColor: tokens.colorNeutralBackground1,
    flexShrink: 0,
  },
  count: {
    fontSize: tokens.fontSizeBase100,
    color: tokens.colorNeutralForeground2,
    flex: 1,
  },
});

export interface MultiSelectBarProps {
  onRemoveSelected?: (ids: string[]) => void;
}

export const MultiSelectBar: FunctionComponent<MultiSelectBarProps> = ({ onRemoveSelected }) => {
  const styles = useStyles();
  const selectedIds = useFilmstripStore((s) => s.selectedIds);
  const clearSelection = useFilmstripStore((s) => s.clearSelection);

  if (selectedIds.length === 0) return null;

  return (
    <div className={styles.root}>
      <Text className={styles.count}>{selectedIds.length} selected</Text>
      <Button
        size="small"
        icon={<SelectAllOff24Regular />}
        onClick={clearSelection}
        title="Clear selection"
      >
        Clear
      </Button>
      {onRemoveSelected && (
        <Button
          size="small"
          icon={<Delete24Regular />}
          onClick={() => onRemoveSelected(selectedIds)}
          title="Remove selected"
        >
          Remove
        </Button>
      )}
    </div>
  );
};
