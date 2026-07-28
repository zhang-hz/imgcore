import { Slider, Input, makeStyles, Label } from '@fluentui/react-components';
import type { FunctionComponent } from 'react';

const useStyles = makeStyles({
  root: {
    display: 'flex',
    flexDirection: 'row',
    alignItems: 'center',
    gap: '8px',
    width: '100%',
  },
  slider: {
    flex: 1,
  },
  input: {
    width: '60px',
    '& input': {
      textAlign: 'right',
    },
  },
});

export interface SliderWidgetProps {
  label: string;
  value: number;
  min: number;
  max: number;
  step?: number;
  unit?: string;
  disabled?: boolean;
  onChange: (value: number) => void;
}

export const SliderWidget: FunctionComponent<SliderWidgetProps> = ({
  label,
  value,
  min,
  max,
  step = 0.01,
  unit,
  disabled = false,
  onChange,
}) => {
  const styles = useStyles();

  return (
    <div className={styles.root} data-testid="slider-widget">
      <Label size="small">{label}</Label>
      <Slider
        className={styles.slider}
        min={min}
        max={max}
        step={step}
        value={value}
        disabled={disabled}
        onChange={(_e, data) => onChange(data.value)}
      />
      <Input
        className={styles.input}
        size="small"
        type="number"
        min={min}
        max={max}
        step={step}
        value={String(value)}
        disabled={disabled}
        onChange={(_e) => {
          const v = parseFloat((_e.target as HTMLInputElement).value);
          if (!isNaN(v)) onChange(Math.max(min, Math.min(max, v)));
        }}
        {...(unit ? { append: unit } : {})}
      />
    </div>
  );
};
