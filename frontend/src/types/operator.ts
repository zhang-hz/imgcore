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
