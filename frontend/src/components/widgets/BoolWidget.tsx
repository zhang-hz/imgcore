import { Switch, Label, makeStyles } from '@fluentui/react-components';
import type { FunctionComponent } from 'react';

const useStyles = makeStyles({
  root: {
    display: 'flex',
    flexDirection: 'row',
    alignItems: 'center',
    justifyContent: 'space-between',
    width: '100%',
    padding: '2px 0',
  },
});

export interface BoolWidgetProps {
  label: string;
  value: boolean;
  disabled?: boolean;
  onChange: (value: boolean) => void;
}

export const BoolWidget: FunctionComponent<BoolWidgetProps> = ({
  label,
  value,
  disabled = false,
  onChange,
}) => {
  const styles = useStyles();

  return (
    <div className={styles.root} data-testid="bool-widget">
      <Label size="small">{label}</Label>
      <Switch
        checked={value}
        disabled={disabled}
        onChange={(_e, data) => onChange(data.checked === true)}
      />
    </div>
  );
};
