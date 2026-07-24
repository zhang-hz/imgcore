import { makeStyles, tokens, Toolbar, ToolbarButton } from '@fluentui/react-components';
import {
  ArrowSort20Regular,
  Search20Regular,
  Settings20Regular,
} from '@fluentui/react-icons';
import type { FunctionComponent } from 'react';

const useStyles = makeStyles({
  root: {
    display: 'flex',
    alignItems: 'center',
    padding: `0 ${tokens.spacingHorizontalS}`,
    borderBottom: `1px solid ${tokens.colorNeutralStroke1}`,
    minHeight: 'var(--toolbar-height)',
    flexShrink: 0,
  },
  spacer: {
    flex: 1,
  },
});

export interface FilmstripToolbarProps {
  onSortToggle?: () => void;
  onSearchToggle?: () => void;
}

export const FilmstripToolbar: FunctionComponent<FilmstripToolbarProps> = ({
  onSortToggle,
  onSearchToggle,
}) => {
  const styles = useStyles();

  return (
    <div className={styles.root}>
      <Toolbar size="small">
        <ToolbarButton icon={<ArrowSort20Regular />} onClick={onSortToggle} title="Sort" />
        <ToolbarButton icon={<Search20Regular />} onClick={onSearchToggle} title="Search" />
      </Toolbar>
      <div className={styles.spacer} />
      <Toolbar size="small">
        <ToolbarButton icon={<Settings20Regular />} title="Filmstrip settings" />
      </Toolbar>
    </div>
  );
};
