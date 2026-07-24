import { makeStyles, tokens, Button, Dropdown, Option, Toolbar, ToolbarButton } from '@fluentui/react-components';
import {
  Play24Regular,
  Square24Regular,
  ArrowReset24Regular,
  DocumentFolder24Regular,
} from '@fluentui/react-icons';
import type { FunctionComponent } from 'react';

const useStyles = makeStyles({
  root: {
    display: 'flex',
    flexDirection: 'column',
    gap: tokens.spacingVerticalS,
  },
  row: {
    display: 'flex',
    alignItems: 'center',
    gap: tokens.spacingHorizontalS,
  },
  dropdown: {
    flex: 1,
  },
  label: {
    fontSize: tokens.fontSizeBase200,
    color: tokens.colorNeutralForeground2,
    minWidth: '60px',
  },
});

export const BatchControls: FunctionComponent = () => {
  const styles = useStyles();

  return (
    <div className={styles.root}>
      <div className={styles.row}>
        <span className={styles.label}>Preset:</span>
        <Dropdown className={styles.dropdown} placeholder="Select preset..." size="small">
          <Option>Default</Option>
        </Dropdown>
        <Button icon={<DocumentFolder24Regular />} size="small" title="Output folder" />
      </div>
      <div className={styles.row}>
        <span className={styles.label}>Files:</span>
        <span style={{ fontSize: tokens.fontSizeBase200, color: tokens.colorNeutralForeground2 }}>
          0 selected
        </span>
      </div>
      <Toolbar>
        <ToolbarButton icon={<Play24Regular />}>Run</ToolbarButton>
        <ToolbarButton icon={<Square24Regular />}>Stop</ToolbarButton>
        <ToolbarButton icon={<ArrowReset24Regular />}>Reset</ToolbarButton>
      </Toolbar>
    </div>
  );
};
