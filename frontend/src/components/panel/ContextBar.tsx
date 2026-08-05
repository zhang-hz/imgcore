import { makeStyles, tokens, Toolbar, ToolbarButton, ToolbarDivider, ToggleButton } from '@fluentui/react-components';
import {
  PanelLeftContract24Regular,
  AppsList24Regular,
  BookmarkMultiple24Regular,
  Group24Regular,
} from '@fluentui/react-icons';
import type { FunctionComponent } from 'react';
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
  /** F03：Collapse panel 按钮回调——由宿主（DevelopView 右面板）接线折叠逻辑 */
  onTogglePanel?: () => void;
}

export const ContextBar: FunctionComponent<ContextBarProps> = ({
  onTogglePluginBrowser,
  onToggleOverride,
  overrideEnabled = false,
  onTogglePanel,
}) => {
  const styles = useStyles();
  // F02：分组数据源统一 useFilmstripStore（旧实现读 useAppStore.groups——
  // 分组 CRUD 只更新 filmstrip store，ContextBar 永远看不到新分组；
  // 过滤条件写 activeGroupId 与 ImageList 过滤一致）
  const groups = useFilmstripStore((s) => s.groups);
  const activeGroupId = useFilmstripStore((s) => s.activeGroupId);
  const setActiveGroup = useFilmstripStore((s) => s.setActiveGroup);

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
            appearance={activeGroupId === null ? 'primary' : 'subtle'}
            onClick={() => setActiveGroup(null)}
          >
            All
          </ToolbarButton>
          {groups.map((g) => (
            <ToolbarButton
              key={g.id}
              className={styles.groupButton}
              title={g.name}
              appearance={activeGroupId === g.id ? 'primary' : 'subtle'}
              onClick={() => setActiveGroup(g.id)}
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
          onClick={onTogglePanel}
          data-testid="collapse-panel-button"
        />
      </Toolbar>
    </div>
  );
};
