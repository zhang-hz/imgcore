import { Select, Label, makeStyles } from '@fluentui/react-components';
import type { FunctionComponent } from 'react';

const useStyles = makeStyles({
  root: {
    display: 'flex',
    flexDirection: 'row',
    alignItems: 'center',
    gap: '8px',
    width: '100%',
  },
  select: {
    flex: 1,
  },
});

export interface EnumWidgetProps {
  label: string;
  value: string;
  options: string[];
  labels?: string[];
  disabled?: boolean;
  onChange: (value: string) => void;
}

export const EnumWidget: FunctionComponent<EnumWidgetProps> = ({
  label,
  value,
  options,
  labels,
  disabled = false,
  onChange,
}) => {
  const styles = useStyles();

  return (
    <div className={styles.root} data-testid="enum-widget">
      <Label size="small">{label}</Label>
      <Select
        className={styles.select}
        size="small"
        value={value}
        disabled={disabled}
        onChange={(_e, data) => onChange(data.value)}
      >
        {options.map((opt, i) => (
          <option key={opt} value={opt}>
            {labels?.[i] ?? opt}
          </option>
        ))}
      </Select>
    </div>
  );
};
