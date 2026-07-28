import { Input, Label, makeStyles } from '@fluentui/react-components';
import type { FunctionComponent } from 'react';

const useStyles = makeStyles({
  root: {
    display: 'flex',
    flexDirection: 'row',
    alignItems: 'center',
    gap: '8px',
    width: '100%',
  },
  input: {
    width: '80px',
    '& input': {
      textAlign: 'right',
    },
  },
});

export interface NumberWidgetProps {
  label: string;
  value: number;
  min?: number;
  max?: number;
  step?: number;
  unit?: string;
  disabled?: boolean;
  onChange: (value: number) => void;
}

export const NumberWidget: FunctionComponent<NumberWidgetProps> = ({
  label,
  value,
  min,
  max,
  step = 1,
  unit,
  disabled = false,
  onChange,
}) => {
  const styles = useStyles();

  const handleChange = (val: string) => {
    const v = parseFloat(val);
    if (!isNaN(v)) {
      let clamped = v;
      if (min !== undefined) clamped = Math.max(min, clamped);
      if (max !== undefined) clamped = Math.min(max, clamped);
      onChange(clamped);
    }
  };

  return (
    <div className={styles.root} data-testid="number-widget">
      <Label size="small">{label}</Label>
      <Input
        className={styles.input}
        size="small"
        type="number"
        min={min}
        max={max}
        step={step}
        value={String(value)}
        disabled={disabled}
        onChange={(_e) => handleChange((_e.target as HTMLInputElement).value)}
        {...(unit ? { append: unit } : {})}
      />
    </div>
  );
};
