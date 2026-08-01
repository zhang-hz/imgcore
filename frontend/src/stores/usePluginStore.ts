import { create } from 'zustand';
import { subscribeWithSelector } from 'zustand/middleware';
import type { OpSchema, OpCategory, ParamSchema, ParamType } from '../types/schema';
import type { OperatorDescriptor, OpCategoryDef, OperatorSchema } from '../types/operator';
import { operatorsApi } from '../api/operators';
import { useToastStore } from './useToastStore';

export interface PluginState {
  // --- V1 properties (kept for backward compatibility) ---
  categories: OpCategory[];
  setCategories: (categories: OpCategory[]) => void;

  allOperators: OpSchema[];
  setAllOperators: (ops: OpSchema[]) => void;

  searchQuery: string;
  setSearchQuery: (query: string) => void;
  filteredOperators: () => OpSchema[];

  selectedCategory: string | null;
  setSelectedCategory: (id: string | null) => void;

  isLoading: boolean;
  setIsLoading: (loading: boolean) => void;

  // --- V2 properties (API-backed) ---
  plugins: OperatorDescriptor[];
  categoryDefs: OpCategoryDef[];
  schemas: Record<string, ParamSchema[]>;
  // NOTE: schemas was changed from Map<string, OperatorSchema> to Record<string, ParamSchema[]>
  // This is an intentional breaking change — consumers were updated to use the new shape.
  selectedPluginId: string | null;

  // V2 computed
  filteredPlugins: OperatorDescriptor[];

  // V2 actions
  loadPlugins: () => Promise<void>;
  loadCategories: () => Promise<void>;
  loadSchema: (opId: string) => Promise<void>;
  selectPlugin: (id: string | null) => void;
  setSearch: (query: string) => void;
}

export const usePluginStore = create<PluginState>()(
  subscribeWithSelector((set, get) => ({
    // --- V1 state & methods ---
    categories: [],
    setCategories: (cats) => set({ categories: cats }),

    allOperators: [],
    setAllOperators: (ops) => set({ allOperators: ops }),

    searchQuery: '',
    setSearchQuery: (query) => set({ searchQuery: query, filteredPlugins: applyFilter(get().plugins, query, get().selectedCategory) }),

    filteredOperators: () => {
      const { allOperators, searchQuery, selectedCategory } = get();
      let result = allOperators;
      if (selectedCategory) {
        result = result.filter((op) => op.category === selectedCategory);
      }
      if (searchQuery) {
        const q = searchQuery.toLowerCase();
        result = result.filter(
          (op) =>
            op.name.toLowerCase().includes(q) ||
            op.description.toLowerCase().includes(q) ||
            op.op_id.toLowerCase().includes(q),
        );
      }
      return result;
    },

    selectedCategory: null,
    setSelectedCategory: (id) => set((s) => ({
      selectedCategory: id,
      filteredPlugins: applyFilter(s.plugins, s.searchQuery, id),
    })),

    isLoading: false,
    setIsLoading: (loading) => set({ isLoading: loading }),

    // --- V2 state ---
    plugins: [],
    categoryDefs: [],
    schemas: {},
    selectedPluginId: null,

    filteredPlugins: [],

    // --- V2 actions ---
    loadPlugins: async () => {
      try {
        const plugins = await operatorsApi.list();
        set((s) => ({ plugins, filteredPlugins: applyFilter(plugins, s.searchQuery, s.selectedCategory) }));
      } catch (e) {
        console.warn('Failed to load plugins:', e);
      }
    },

    loadCategories: async () => {
      try {
        const defs = await operatorsApi.categories();
        set({ categoryDefs: defs });
      } catch (e) {
        console.warn('Failed to load categories:', e);
      }
    },

    loadSchema: async (opId) => {
      const cached = get().schemas[opId];
      if (cached) return;
      try {
        const schema = await operatorsApi.schema(opId);
        const paramSchemas = convertOperatorSchemaToParamSchemas(schema);
        set((s) => ({ schemas: { ...s.schemas, [opId]: paramSchemas } }));
      } catch (e) {
        console.warn(`Failed to load schema for ${opId}:`, e);
        // Show toast in production (non-devmode)
        if (typeof import.meta !== 'undefined' && !import.meta.env?.DEV) {
          useToastStore.getState().showToast({ type: 'error', title: 'Failed to load plugin schema', message: String(e) });
        }
      }
    },

    selectPlugin: (id) => set({ selectedPluginId: id }),

    setSearch: (query) => {
      set((s) => ({
        searchQuery: query,
        filteredPlugins: applyFilter(s.plugins, query, s.selectedCategory),
      }));
    },
  })),
);

function applyFilter(plugins: OperatorDescriptor[], query: string, category: string | null): OperatorDescriptor[] {
  let result = plugins;
  if (category) {
    result = result.filter((p) => p.category === category);
  }
  if (query) {
    const q = query.toLowerCase();
    result = result.filter(
      (p) =>
        (p.display_name ?? p.name).toLowerCase().includes(q) ||
        p.id.toLowerCase().includes(q),
    );
  }
  return result;
}

/**
 * widget 名 → ParamType 映射。
 *
 * 契约修复（产品 bug B1）：后端 operators_schema 发送 PascalCase widget 名
 * （"Slider"/"Number"/"Bool"/"Enum"/"Curve"/"Text"），而 WidgetKind 联合类型为
 * 小写 —— 直接 switch 会全部落空导致所有参数渲染为文本输入。此处统一先
 * 小写化再匹配；"Text" → 'string'（文本输入），未知值兜底 'string' 保持
 * 文本输入行为不变。
 */
function widgetKindToParamType(widget: string): ParamType {
  switch (widget.toLowerCase()) {
    case 'slider': return 'f32';
    case 'number': return 'f32';
    case 'enum': return 'enum';
    case 'bool': return 'bool';
    case 'color': return 'color';
    case 'curve': return 'curve';
    case 'path': return 'string';
    case 'text': return 'string';
    default: return 'string';
  }
}

function convertOperatorSchemaToParamSchemas(schema: OperatorSchema): ParamSchema[] {
  return schema.parameters.map((p) => ({
    key: p.key,
    label: p.label,
    type: widgetKindToParamType(p.widget),
    default_value: p.default,
    min: p.min,
    max: p.max,
    step: p.step,
    unit: p.unit,
    enum_values: p.enum_values,
    enum_labels: p.enum_labels,
    description: p.description,
    group: p.group,
    visible: true,
  }));
}
