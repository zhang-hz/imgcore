import { api } from './client';
import type { OperatorDescriptor, OpCategoryDef, OperatorSchema } from '../types/operator';

export const operatorsApi = {
  list: () => api.invoke<OperatorDescriptor[]>('operators.list'),
  categories: () => api.invoke<OpCategoryDef[]>('operators.categories'),
  schema: (opId: string) => api.invoke<OperatorSchema>('operators.schema', { opId }),
};
