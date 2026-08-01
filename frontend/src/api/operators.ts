import { api } from './client';
import type { OperatorDescriptor, OpCategoryDef, OperatorSchema } from '../types/operator';

export const operatorsApi = {
  list: () => api.invoke<OperatorDescriptor[]>('operators_list'),
  categories: () => api.invoke<OpCategoryDef[]>('operators_categories'),
  schema: (opId: string) => api.invoke<OperatorSchema>('operators_schema', { opId }),
};
