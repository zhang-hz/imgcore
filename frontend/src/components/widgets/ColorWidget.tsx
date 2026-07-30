import { Input, Label, makeStyles } from '@fluentui/react-components';
import type { FunctionComponent } from 'react';
import { useRef, useCallback } from 'react';

const useStyles = makeStyles({
  root: {
    display: 'flex',
    flexDirection: 'row',
    alignItems: 'center',
    gap: '8px',
    width: '100%',
  },
  swatch: {
    width: '28px',
    height: '28px',
    borderRadius: '4px',
    border: '1px solid var(--colorNeutralStroke1)',
    cursor: 'pointer',
    flexShrink: 0,
  },
  swatchDisabled: {
    cursor: 'default',
    opacity: 0.6,
  },
  input: {
    flex: 1,
  },
});

export interface ColorWidgetProps {
  label: string;
  value: string;
  disabled?: boolean;
  onChange: (value: string) => void;
}

export const ColorWidget: FunctionComponent<ColorWidgetProps> = ({
  label,
  value,
  disabled = false,
  onChange,
}) => {
  const styles = useStyles();
  const colorInputRef = useRef<HTMLInputElement>(null);

  const displayValue = value || '#000000';

  const handleSwatchClick = useCallback(() => {
    if (disabled) return;
    colorInputRef.current?.click();
  }, [disabled]);

  const handleColorChange = useCallback(
    (e: React.ChangeEvent<HTMLInputElement>) => {
      onChange(e.target.value);
    },
    [onChange],
  );

  const handleTextChange = useCallback(
    (_e: React.ChangeEvent<HTMLInputElement>) => {
      const newValue = (_e.target as HTMLInputElement).value;
      onChange(newValue);
    },
    [onChange],
  );

  return (
    <div data-testid="color-widget">
      <Label size="small">{label}</Label>
      <div className={styles.root}>
        <div
          data-testid="color-swatch"
          className={`${styles.swatch} ${disabled ? styles.swatchDisabled : ''}`}
          style={{ backgroundColor: displayValue }}
          onClick={handleSwatchClick}
          role="button"
          tabIndex={disabled ? -1 : 0}
          onKeyDown={(e) => {
            if (e.key === 'Enter' || e.key === ' ') {
              handleSwatchClick();
            }
          }}
          aria-label={`Color swatch for ${label}`}
        />
        <input
          ref={colorInputRef}
          type="color"
          value={displayValue}
          onChange={handleColorChange}
          disabled={disabled}
          style={{ display: 'none' }}
          aria-hidden="true"
        />
        <Input
          className={styles.input}
          size="small"
          value={displayValue}
          disabled={disabled}
          onChange={handleTextChange}
        />
      </div>
    </div>
  );
};
