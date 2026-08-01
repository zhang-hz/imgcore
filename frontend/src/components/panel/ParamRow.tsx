import { makeStyles, tokens, Text, mergeClasses } from '@fluentui/react-components';
import type { FunctionComponent } from 'react';
import { OverrideDot } from '../common/OverrideDot';
import { SliderWidget } from '../widgets/SliderWidget';
import { NumberWidget } from '../widgets/NumberWidget';
import { EnumWidget } from '../widgets/EnumWidget';
import { BoolWidget } from '../widgets/BoolWidget';
import { TextWidget } from '../widgets/TextWidget';
import { ColorWidget } from '../widgets/ColorWidget';
import { CurveWidget } from '../widgets/CurveWidget';
import type { ParamSchema } from '../../types/schema';

export type OverrideMode = 'inherited' | 'override' | 'expression';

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
  rootOverride: {
    borderLeft: `3px solid var(--color-override)`,
    backgroundColor: tokens.colorNeutralBackground1Hover,
  },
  rootExpression: {
    borderLeft: `3px solid var(--color-brand-foreground1)`,
    backgroundColor: tokens.colorNeutralBackground1Hover,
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
  labelOverride: {
    color: 'var(--color-override)',
  },
  labelExpression: {
    color: 'var(--color-brand-foreground1)',
  },
  description: {
    fontSize: tokens.fontSizeBase100,
    color: tokens.colorNeutralForeground3,
  },
  inheritedHint: {
    fontSize: tokens.fontSizeBase100,
    color: tokens.colorNeutralForeground4,
    fontStyle: 'italic',
  },
  expressionHint: {
    fontSize: tokens.fontSizeBase100,
    color: 'var(--color-brand-foreground1)',
    fontFamily: 'monospace',
  },
  disabled: {
    opacity: 0.6,
  },
});

export interface ParamRowProps {
  schema: ParamSchema;
  value: unknown;
  hasOverride: boolean;
  overrideMode?: OverrideMode;
  disabled?: boolean;
  onChange: (value: unknown) => void;
}

export const ParamRow: FunctionComponent<ParamRowProps> = ({
  schema,
  value,
  hasOverride,
  overrideMode = hasOverride ? 'override' : 'inherited',
  disabled = false,
  onChange,
}) => {
  const styles = useStyles();

  const isDisabled = disabled || schema.visible === false;

  const rootClass = mergeClasses(
    styles.root,
    overrideMode === 'override' && styles.rootOverride,
    overrideMode === 'expression' && styles.rootExpression,
    isDisabled && styles.disabled,
  );

  const labelClass = mergeClasses(
    styles.label,
    overrideMode === 'override' && styles.labelOverride,
    overrideMode === 'expression' && styles.labelExpression,
  );

  const renderWidget = () => {
    const commonProps = {
      label: schema.label ?? schema.key,
      disabled: isDisabled,
    };

    switch (schema.type) {
      case 'f32':
      case 'i32':
      case 'u32': {
        // null 须视为"无界"：后端 Number 控件的 min/max 为 null（serde Option），
        // `!== undefined` 会把 null 当有界 → SliderWidget max=null → 变更被钳到 min
        // （E2E 07 crop width 实测 400 → 1）——用 != null 同时排除 null/undefined
        if (schema.min != null && schema.max != null) {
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
      case 'color':
        return (
          <ColorWidget
            {...commonProps}
            value={(value as string) ?? (schema.default_value as string ?? '#000000')}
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

  const renderModeHint = () => {
    if (overrideMode === 'inherited') {
      return (
        <Text className={styles.inheritedHint}>
          Inherited from base
        </Text>
      );
    }
    if (overrideMode === 'expression') {
      const displayValue = typeof value === 'string' ? value : JSON.stringify(value);
      return (
        <Text className={styles.expressionHint}>
          = {displayValue}
        </Text>
      );
    }
    return null;
  };

  return (
    <div className={rootClass} data-testid="param-row">
      <div className={styles.topRow}>
        {overrideMode === 'override' && <OverrideDot size="small" />}
        <Text className={labelClass}>{schema.label ?? schema.key}</Text>
      </div>
      {schema.description && !schema.label?.includes('tone curve') && (
        <Text className={styles.description}>{schema.description}</Text>
      )}
      {overrideMode !== 'expression' && renderWidget()}
      {renderModeHint()}
    </div>
  );
};
