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
      // F02：loadPlugins 正确设置 isLoading（旧实现成功/失败都不触碰，
      // PluginBrowser 的加载态永不显示）
      set({ isLoading: true });
      try {
        const plugins = await operatorsApi.list();
        set((s) => ({ plugins, filteredPlugins: applyFilter(plugins, s.searchQuery, s.selectedCategory) }));
      } catch (e) {
        console.warn('Failed to load plugins:', e);
      } finally {
        set({ isLoading: false });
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
 *
 * 审计 F04：后端推断（crates/imgcore-tui/src/commands/operators/mod_utils.rs）
 * 只产出上述六种 widget，'color'/'path' 分支在实现中永不触发。ColorWidget
 * 组件已删除——'color' 映射到 'string'（TextWidget 兜底渲染），与 ParamRow
 * 的 default 分支行为一致。
 *
 * 审计 F08：widget 名只编码控件形状（Slider/Number），不编码数值类型——
 * crop x/y/width/height 等 "integer" JSON Schema 经 mod_utils 推断后与
 * "number" 参数同为 "Slider"（step 0.01），整数性在此丢失。整数标记由
 * convertOperatorSchemaToParamSchemas 的 value_type 透传（后端 ParamDef
 * 发送 "integer"/"number" 等原始 JSON Schema type 时生效），此处仅作
 * widget 推断兜底。
 */
function widgetKindToParamType(widget: string): ParamType {
  switch (widget.toLowerCase()) {
    case 'slider': return 'f32';
    case 'number': return 'f32';
    case 'enum': return 'enum';
    case 'bool': return 'bool';
    case 'color': return 'string'; // 后端永不产出（F04）；TextWidget 兜底
    case 'curve': return 'curve';
    case 'path': return 'string';
    case 'text': return 'string';
    default: return 'string';
  }
}

/** JSON Schema 原始类型名 → ParamType（与 ParamSchema 联合类型对齐）。 */
function jsonTypeToParamType(t: string): ParamType | null {
  switch (t) {
    case 'integer': return 'i32';   // 后端整数参数（crop x/y/width/height、JPEG 等 effort/quality）
    case 'number': return 'f32';
    case 'boolean': return 'bool';
    case 'string': return 'string';
    case 'enum': return 'enum';
    case 'array': return 'curve';
    default: return null;           // 未知类型回退 widget 推断
  }
}

function convertOperatorSchemaToParamSchemas(schema: OperatorSchema): ParamSchema[] {
  return schema.parameters.map((p) => {
    // 审计 F08：后端 ParamDef 现无 value_type 字段（整数性在 widget 推断时
    // 丢失），此处预留透传——后端补发原始 JSON Schema 类型后整数参数自动
    // 获得整数语义；字段缺失时回退 widget 推断（全部数值参数按 f32）。
    // 小数入参由后端 set_params 的 schema 校验（audit F19）兜底拒绝。
    const valueType = (p as { value_type?: string }).value_type;
    const type = valueType ? (jsonTypeToParamType(valueType) ?? widgetKindToParamType(p.widget)) : widgetKindToParamType(p.widget);
    return {
      key: p.key,
      label: p.label,
      type,
      default_value: p.default,
      min: p.min,
      max: p.max,
      // 整数参数不允许小数步进：后端对 integer 参数仍发 step=0.01 时强制 1
      //（F08——小数滑进整数参数会被后端拒绝，前端不应邀请输入）
      step: type === 'i32' || type === 'u32' ? 1 : p.step,
      unit: p.unit,
      enum_values: p.enum_values,
      enum_labels: p.enum_labels,
      description: p.description,
      group: p.group,
      visible: true,
    };
  });
}
