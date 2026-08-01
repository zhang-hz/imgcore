import { makeStyles, tokens, Toolbar, ToolbarButton, ToolbarDivider, ToggleButton } from '@fluentui/react-components';
import {
  PanelLeftContract24Regular,
  AppsList24Regular,
  BookmarkMultiple24Regular,
  Group24Regular,
} from '@fluentui/react-icons';
import type { FunctionComponent } from 'react';
import { useAppStore } from '../../stores/useAppStore';
import { useFilmstripStore } from '../../stores/useFilmstripStore';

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
  scopeButton: {
    fontSize: tokens.fontSizeBase100,
  },
  groupButton: {
    fontSize: tokens.fontSizeBase100,
    maxWidth: '80px',
    overflow: 'hidden',
    textOverflow: 'ellipsis',
    whiteSpace: 'nowrap',
  },
  scopeSection: {
    display: 'flex',
    alignItems: 'center',
    gap: tokens.spacingHorizontalXS,
    marginLeft: tokens.spacingHorizontalXS,
  },
});

export interface ContextBarProps {
  onTogglePluginBrowser?: () => void;
  onToggleOverride?: () => void;
  overrideEnabled?: boolean;
}

export const ContextBar: FunctionComponent<ContextBarProps> = ({
  onTogglePluginBrowser,
  onToggleOverride,
  overrideEnabled = false,
}) => {
  const styles = useStyles();
  const groups = useAppStore((s) => s.groups);
  const filterMode = useFilmstripStore((s) => s.filterMode);
  const filterGroupId = useFilmstripStore((s) => s.filterGroupId);
  const setFilterMode = useFilmstripStore((s) => s.setFilterMode);
  const setFilterGroupId = useFilmstripStore((s) => s.setFilterGroupId);

  const hasGroups = groups.length > 0;

  return (
    <div className={styles.root} data-testid="context-bar">
      <Toolbar size="small">
        {onTogglePluginBrowser && (
          <ToolbarButton
            icon={<AppsList24Regular />}
            onClick={onTogglePluginBrowser}
            title="Plugin Browser"
          />
        )}
        <ToolbarDivider />
        <ToggleButton
          size="small"
          icon={<BookmarkMultiple24Regular />}
          checked={overrideEnabled}
          onClick={onToggleOverride}
          title="Override mode"
          data-testid="override-toggle"
        >
          Override
        </ToggleButton>
      </Toolbar>
      {hasGroups && (
        <div className={styles.scopeSection}>
          <ToolbarDivider />
          <ToolbarButton
            icon={<Group24Regular />}
            className={styles.scopeButton}
            title="Show all images"
            appearance={filterMode === 'all' ? 'primary' : 'subtle'}
            onClick={() => {
              setFilterMode('all');
              setFilterGroupId(null);
            }}
          >
            All
          </ToolbarButton>
          {groups.map((g) => (
            <ToolbarButton
              key={g.id}
              className={styles.groupButton}
              title={g.name}
              appearance={filterMode === 'group' && filterGroupId === g.id ? 'primary' : 'subtle'}
              onClick={() => {
                setFilterMode('group');
                setFilterGroupId(g.id);
              }}
            >
              {g.name}
            </ToolbarButton>
          ))}
        </div>
      )}
      <div className={styles.spacer} />
      <Toolbar size="small">
        <ToolbarButton
          icon={<PanelLeftContract24Regular />}
          title="Collapse panel"
        />
      </Toolbar>
    </div>
  );
};
