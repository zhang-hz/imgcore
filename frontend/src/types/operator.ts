import type { ParamSchema } from './schema';

export type OperatorId = string;

export interface OperatorDescriptor {
  id: OperatorId;
  name: string;
  description: string;
  category: string;
  icon?: string;
  params: ParamSchema[];
  inputPorts: string[];
  outputPorts: string[];
  version: string;
}

export interface OperatorParam {
  key: string;
  value: unknown;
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
