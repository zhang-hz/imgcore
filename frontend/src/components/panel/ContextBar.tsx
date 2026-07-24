import { makeStyles, tokens, Toolbar, ToolbarButton, ToolbarDivider, ToggleButton } from '@fluentui/react-components';
import {
  PanelLeftContract24Regular,
  AppsList24Regular,
  BookmarkMultiple24Regular,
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

  return (
    <div className={styles.root}>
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
        >
          Override
        </ToggleButton>
      </Toolbar>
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
