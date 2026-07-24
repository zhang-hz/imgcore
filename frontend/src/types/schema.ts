/** Mirror of imgcore Rust ParamSchema types for frontend use. */

export type ParamType = 'f32' | 'i32' | 'u32' | 'bool' | 'string' | 'enum' | 'color' | 'curve' | 'point';

export interface ParamSchema {
  key: string;
  label: string;
  type: ParamType;
  default_value: unknown;
  min?: number;
  max?: number;
  step?: number;
  unit?: string;
  enum_values?: string[];
  enum_labels?: string[];
  description?: string;
  group?: string;
  visible?: boolean;
}

export interface OpSchema {
  op_id: string;
  name: string;
  description: string;
  category: string;
  icon?: string;
  params: ParamSchema[];
  input_ports: string[];
  output_ports: string[];
  version: string;
}

export interface OpCategory {
  id: string;
  name: string;
  icon?: string;
  operators: OpSchema[];
}
