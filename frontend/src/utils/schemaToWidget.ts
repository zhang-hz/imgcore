import type { ParamSchema } from '../types/schema';

// ---------------------------------------------------------------------------
// Widget type discriminator
// ---------------------------------------------------------------------------

export type WidgetType =
  | 'slider'
  | 'number'
  | 'enum'
  | 'bool'
  | 'text'
  | 'curve'
  | 'color';

/** Infer the widget type that best represents a given schema. */
export function inferWidgetType(schema: ParamSchema): WidgetType {
  switch (schema.type) {
    case 'f32':
    case 'i32':
    case 'u32':
      if (schema.min !== undefined && schema.max !== undefined) {
        return 'slider';
      }
      return 'number';

    case 'bool':
      return 'bool';

    case 'string':
      if (schema.enum_values && schema.enum_values.length > 0) {
        return 'enum';
      }
      return 'text';

    case 'enum':
      return 'enum';

    case 'curve':
      return 'curve';

    case 'color':
      return 'color';

    default:
      return 'text';
  }
}

// ---------------------------------------------------------------------------
// Props derivation
// ---------------------------------------------------------------------------

export type SliderProps = {
  label: string;
  min: number;
  max: number;
  step?: number;
  unit?: string;
};

export type NumberProps = {
  label: string;
  min?: number;
  max?: number;
  step?: number;
  unit?: string;
};

export type EnumProps = {
  label: string;
  options: string[];
  labels?: string[];
};

export type BoolProps = {
  label: string;
};

export type TextProps = {
  label: string;
  placeholder?: string;
  multiline?: boolean;
};

export type CurveProps = {
  label: string;
};

export type ColorProps = {
  label: string;
};

export type WidgetProps =
  | SliderProps
  | NumberProps
  | EnumProps
  | BoolProps
  | TextProps
  | CurveProps
  | ColorProps;

/**
 * Derive widget props (without value/onChange) from a schema.
 *
 * 审计 F08：i32/u32（整数 schema）必须获得整数语义——滑杆步长强制为 1
 * （整数参数不允许小数步进；schema 声明的分数 step 对整数参数无意义，
 * 原样透传会让小数滑进后端整数参数被 as_u64/schema 校验拒绝）。
 * f32 保留 schema.step（SliderWidget 缺省 0.01）。
 */
export function schemaToProps(schema: ParamSchema): WidgetProps {
  switch (schema.type) {
    case 'f32':
    case 'i32':
    case 'u32':
      // 整数参数的最小/最大/步长一并取整：min/max 由调用方保证为整数，
      // step 此处强制 1（小数步进在整数滑杆上无意义且放行小数）
      if (schema.min !== undefined && schema.max !== undefined) {
        return {
          label: schema.label,
          min: schema.min,
          max: schema.max,
          step: schema.type === 'f32' ? schema.step : 1,
          unit: schema.unit,
        } satisfies SliderProps;
      }
      return {
        label: schema.label,
        min: schema.min,
        max: schema.max,
        step: schema.type === 'f32' ? (schema.step ?? 1) : 1,
        unit: schema.unit,
      } satisfies NumberProps;

    case 'bool':
      return { label: schema.label } satisfies BoolProps;

    case 'string':
      if (schema.enum_values && schema.enum_values.length > 0) {
        return {
          label: schema.label,
          options: schema.enum_values,
          labels: schema.enum_labels,
        } satisfies EnumProps;
      }
      return {
        label: schema.label,
        placeholder: schema.description,
      } satisfies TextProps;

    case 'enum':
      return {
        label: schema.label,
        options: schema.enum_values ?? [],
        labels: schema.enum_labels,
      } satisfies EnumProps;

    case 'curve':
      return { label: schema.label } satisfies CurveProps;

    case 'color':
      return { label: schema.label } satisfies ColorProps;

    default:
      return { label: schema.label } satisfies TextProps;
  }
}

// ---------------------------------------------------------------------------
// Combined resolution
// ---------------------------------------------------------------------------

export type WidgetConfig = {
  type: WidgetType;
  props: WidgetProps;
};

/**
 * Convert a ParamSchema into a widget type + props bundle.
 * A rendering layer can then dispatch to the correct widget component
 * via the `type` discriminator.
 */
export function propertyToWidget(schema: ParamSchema): WidgetConfig {
  return { type: inferWidgetType(schema), props: schemaToProps(schema) };
}

// ---------------------------------------------------------------------------
// Legacy helper (used by ParamRow / inline wiring)
// ---------------------------------------------------------------------------

export interface WidgetConfigWithValue {
  type: WidgetType;
  schema: ParamSchema;
  value: unknown;
  onChange: (value: unknown) => void;
}

/**
 * Convert a ParamSchema into a full widget config that also carries the
 * current value and change handler.  This is the primary function used
 * by ParamRow when building parameter editors.
 */
export function schemaToWidgetConfig(
  schema: ParamSchema,
  currentValue: unknown,
  onChange: (value: unknown) => void,
): WidgetConfigWithValue {
  const value = currentValue ?? schema.default_value;

  return {
    type: inferWidgetType(schema),
    schema,
    value,
    onChange,
  };
}
