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
    flex: 1,
  },
});

export interface TextWidgetProps {
  label: string;
  value: string;
  placeholder?: string;
  multiline?: boolean;
  disabled?: boolean;
  onChange: (value: string) => void;
}

export const TextWidget: FunctionComponent<TextWidgetProps> = ({
  label,
  value,
  placeholder,
  disabled = false,
  onChange,
}) => {
  const styles = useStyles();

  return (
    <div className={styles.root} data-testid="text-widget">
      <Label size="small">{label}</Label>
      <Input
        className={styles.input}
        size="small"
        value={value}
        placeholder={placeholder}
        disabled={disabled}
        onChange={(_e) => onChange((_e.target as HTMLInputElement).value)}
      />
    </div>
  );
};
