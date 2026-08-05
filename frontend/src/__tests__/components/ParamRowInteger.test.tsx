import { describe, it, expect, vi, beforeEach } from 'vitest';
import { render } from '@testing-library/react';
import { usePluginStore } from '../../stores/usePluginStore';
import { ParamRow } from '../../components/panel/ParamRow';
import { schemaToProps } from '../../utils/schemaToWidget';

const mockOperatorsApi = vi.hoisted(() => ({
  list: vi.fn(),
  categories: vi.fn(),
  schema: vi.fn(),
}));

vi.mock('../../api/operators', () => ({
  operatorsApi: mockOperatorsApi,
}));

/**
 * 审计 F08 回归：整数参数必须获得整数语义——
 * ① usePluginStore 转换层识别 value_type='integer' 标记（后端 JSON Schema
 *    "integer" → 'i32'），并强制 step=1（后端 Slider 统一发 step=0.01）；
 * ② ParamRow 渲染该 schema 时滑杆/输入框 step=1（滑杆只能整数步进，
 *    输入框 step=1 触发 HTML 小数校验；小数入参由后端 set_params 的
 *    schema 校验兜底拒绝——audit F19/P1-G）。
 */

/** 与后端 operators_schema 响应形状一致的 ParamDef（含 value_type 标记）。 */
function integerSliderSchema(step = 0.01) {
  return {
    op_id: 'image.crop_rotate_flip',
    display_name: 'Crop',
    description: 'Crop geometry',
    icon: '',
    color: '',
    tags: ['builtin'],
    inputs: [],
    outputs: [],
    groups: [{ name: 'General', collapsed: false }],
    parameters: [
      // crop x/y/width/height 在 JSON Schema 中为 "integer"（value_type 透传）
      { key: 'width', label: 'Width', widget: 'Slider', value_type: 'integer', default: 0, min: 0, max: 10000, step, group: 'General' },
    ],
  };
}

describe('ParamRow 整数参数语义（审计 F08）', () => {
  beforeEach(() => {
    usePluginStore.setState({ schemas: {}, plugins: [], filteredPlugins: [], searchQuery: '', selectedCategory: null });
    vi.clearAllMocks();
  });

  it('integer schema 经转换层映射为 i32 并强制 step=1（后端 step=0.01 不保留）', async () => {
    mockOperatorsApi.schema.mockResolvedValue(integerSliderSchema(0.01));

    await usePluginStore.getState().loadSchema('image.crop_rotate_flip');
    const s = usePluginStore.getState().schemas['image.crop_rotate_flip'];
    expect(s).toBeDefined();
    expect(s![0].type).toBe('i32');
    expect(s![0].step).toBe(1);
  });

  it('integer schema 渲染 slider step=1（range 与 number 输入均为 1）', async () => {
    mockOperatorsApi.schema.mockResolvedValue(integerSliderSchema(0.01));
    await usePluginStore.getState().loadSchema('image.crop_rotate_flip');
    const schema = usePluginStore.getState().schemas['image.crop_rotate_flip']![0];

    const { container } = render(
      <ParamRow schema={schema} value={0} hasOverride={false} onChange={vi.fn()} />,
    );

    const range = container.querySelector('input[type="range"]');
    const numberInputs = container.querySelectorAll('input[type="number"]');
    // 滑杆 step=1：拖拽只能整数步进，不再放行小数（修复前 0.01）
    expect(range?.getAttribute('step')).toBe('1');
    // 数字输入框 step=1：HTML 层拒绝小数（stepMismatch），浏览器提交/步进校验
    expect(numberInputs.length).toBeGreaterThan(0);
    expect(Array.from(numberInputs).every((el) => el.getAttribute('step') === '1')).toBe(true);
  });

  it('无界 integer schema（Number 控件）同样 step=1', async () => {
    mockOperatorsApi.schema.mockResolvedValue({
      op_id: 'jpeg',
      display_name: 'JPEG',
      description: '',
      icon: '',
      color: '',
      tags: [],
      inputs: [],
      outputs: [],
      groups: [],
      parameters: [
        { key: 'effort', label: 'Effort', widget: 'Number', value_type: 'integer', default: 7, min: 1, max: 9, step: 0.01, group: 'General' },
      ],
    });
    await usePluginStore.getState().loadSchema('jpeg');
    const s = usePluginStore.getState().schemas['jpeg'];
    expect(s![0].type).toBe('i32');
    expect(s![0].step).toBe(1);

    const { container } = render(
      <ParamRow schema={s![0]} value={7} hasOverride={false} onChange={vi.fn()} />,
    );
    const input = container.querySelector('input[type="number"]');
    expect(input?.getAttribute('step')).toBe('1');
  });

  it('f32 参数不受影响：类型保持 f32、step 原样透传（B1 契约回归）', async () => {
    mockOperatorsApi.schema.mockResolvedValue({
      op_id: 'exposure',
      display_name: 'Exposure',
      description: '',
      icon: '',
      color: '',
      tags: [],
      inputs: [],
      outputs: [],
      groups: [],
      parameters: [
        { key: 'ev', label: 'EV', widget: 'Slider', value_type: 'number', default: 0.0, min: -5, max: 5, step: 0.01, group: 'General' },
      ],
    });
    await usePluginStore.getState().loadSchema('exposure');
    const s = usePluginStore.getState().schemas['exposure'];
    expect(s![0].type).toBe('f32');
    expect(s![0].step).toBe(0.01);
  });

  it('schemaToProps 整数分支：i32/u32 滑杆 step 强制 1，f32 保留 schema.step', () => {
    const i32Props = schemaToProps({ key: 'x', label: 'X', type: 'i32', default_value: 0, min: 0, max: 100, step: 0.01 });
    expect(i32Props).toEqual(expect.objectContaining({ min: 0, max: 100, step: 1 }));

    const u32Props = schemaToProps({ key: 'n', label: 'N', type: 'u32', default_value: 0, min: 0, max: 10 });
    expect(u32Props).toEqual(expect.objectContaining({ step: 1 }));

    const f32Props = schemaToProps({ key: 'ev', label: 'EV', type: 'f32', default_value: 0, min: -5, max: 5, step: 0.01 });
    expect(f32Props).toEqual(expect.objectContaining({ step: 0.01 }));
  });
});
