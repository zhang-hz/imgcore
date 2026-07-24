import { makeStyles, tokens, Text } from '@fluentui/react-components';
import type { FunctionComponent } from 'react';
import { OverrideDot } from '../common/OverrideDot';
import { SliderWidget } from '../widgets/SliderWidget';
import { NumberWidget } from '../widgets/NumberWidget';
import { EnumWidget } from '../widgets/EnumWidget';
import { BoolWidget } from '../widgets/BoolWidget';
import { TextWidget } from '../widgets/TextWidget';
import { CurveWidget } from '../widgets/CurveWidget';
import type { ParamSchema } from '../../types/schema';

const useStyles = makeStyles({
  root: {
    display: 'flex',
    flexDirection: 'column',
    gap: tokens.spacingVerticalXXS,
    padding: `${tokens.spacingVerticalXS} ${tokens.spacingHorizontalM}`,
    borderBottom: `1px solid ${tokens.colorNeutralStroke2}`,
    '&:hover': {
      backgroundColor: tokens.colorNeutralBackground1Hover,
    },
  },
  topRow: {
    display: 'flex',
    alignItems: 'center',
    gap: tokens.spacingHorizontalXS,
  },
  label: {
    fontSize: tokens.fontSizeBase200,
    color: tokens.colorNeutralForeground2,
    flex: 1,
  },
  overrideActive: {
    color: 'var(--color-override)',
  },
  description: {
    fontSize: tokens.fontSizeBase100,
    color: tokens.colorNeutralForeground3,
  },
});

export interface ParamRowProps {
  schema: ParamSchema;
  value: unknown;
  hasOverride: boolean;
  disabled?: boolean;
  onChange: (value: unknown) => void;
}

export const ParamRow: FunctionComponent<ParamRowProps> = ({
  schema,
  value,
  hasOverride,
  disabled = false,
  onChange,
}) => {
  const styles = useStyles();
  const labelClass = hasOverride ? `${styles.label} ${styles.overrideActive}` : styles.label;

  const renderWidget = () => {
    const commonProps = {
      label: schema.label ?? schema.key,
      disabled: disabled || (schema.visible === false),
    };

    switch (schema.type) {
      case 'f32':
      case 'i32':
      case 'u32': {
        if (schema.min !== undefined && schema.max !== undefined) {
          return (
            <SliderWidget
              {...commonProps}
              value={(value as number) ?? (schema.default_value as number ?? 0)}
              min={schema.min}
              max={schema.max}
              step={schema.step ?? (schema.type === 'f32' ? 0.01 : 1)}
              unit={schema.unit}
              onChange={(v) => onChange(v)}
            />
          );
        }
        return (
          <NumberWidget
            {...commonProps}
            value={(value as number) ?? (schema.default_value as number ?? 0)}
            min={schema.min}
            max={schema.max}
            step={schema.step ?? 1}
            unit={schema.unit}
            onChange={(v) => onChange(v)}
          />
        );
      }
      case 'bool':
        return (
          <BoolWidget
            {...commonProps}
            value={(value as boolean) ?? (schema.default_value as boolean ?? false)}
            onChange={(v) => onChange(v)}
          />
        );
      case 'string':
      case 'enum':
        if (schema.enum_values && schema.enum_values.length > 0) {
          return (
            <EnumWidget
              {...commonProps}
              value={(value as string) ?? (schema.default_value as string ?? '')}
              options={schema.enum_values}
              labels={schema.enum_labels}
              onChange={(v) => onChange(v)}
            />
          );
        }
        return (
          <TextWidget
            {...commonProps}
            value={(value as string) ?? (schema.default_value as string ?? '')}
            onChange={(v) => onChange(v)}
          />
        );
      case 'curve':
        return (
          <CurveWidget
            {...commonProps}
            value={(value as Array<{ x: number; y: number }>) ?? []}
            onChange={(v) => onChange(v)}
          />
        );
      default:
        return (
          <TextWidget
            {...commonProps}
            value={String(value ?? schema.default_value ?? '')}
            onChange={(v) => onChange(v)}
          />
        );
    }
  };

  return (
    <div className={styles.root}>
      <div className={styles.topRow}>
        {hasOverride && <OverrideDot size="small" />}
        <Text className={labelClass}>{schema.label ?? schema.key}</Text>
      </div>
      {schema.description && !schema.label?.includes('tone curve') && (
        <Text className={styles.description}>{schema.description}</Text>
      )}
      {renderWidget()}
    </div>
  );
};
