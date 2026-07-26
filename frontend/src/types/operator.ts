import type { OpCategoryKind, ParamSchema } from './schema';

export type OperatorId = string;

export interface OperatorDescriptor {
  id: OperatorId;
  name: string;
  description: string;
  category: OpCategoryKind;
  icon?: string;
  params: ParamSchema[];
  inputPorts: string[];
  outputPorts: string[];
  version: string;
  // New v2 API fields
  display_name?: string;
  color?: string;         // hex "#ef4444"
  tags?: string[];
  is_builtin?: boolean;
}

export interface OperatorInstance {
  id: string;
  opId: OperatorId;
  x: number;
  y: number;
  params: Record<string, unknown>;
  enabled: boolean;
  label?: string;
}

// New v2 API types
export interface OpCategoryDef {
  id: string;
  name: string;
  color: string;
  count: number;
}

export interface OperatorSchema {
  op_id: string;
  display_name: string;
  description: string;
  icon: string;
  color: string;
  tags: string[];
  inputs: PortDef[];
  outputs: PortDef[];
  parameters: ParamDef[];
  groups: ParamGroupDef[];
}

export interface PortDef {
  id: string;
  name: string;
  data_type: 'image' | 'mask' | 'metadata';
  required: boolean;
}

export interface ParamDef {
  key: string;
  label: string;
  description?: string;
  widget: WidgetKind;
  default: unknown;
  min?: number;
  max?: number;
  step?: number;
  unit?: string;
  enum_values?: string[];
  enum_labels?: string[];
  group: string;
}

export interface ParamGroupDef {
  name: string;
  collapsed: boolean;
}

export type WidgetKind =
  | 'slider' | 'number' | 'enum' | 'bool'
  | 'color' | 'curve' | 'path';

// Backward-compat for existing code
export type OperatorInstanceCompat = Record<string, unknown>;
