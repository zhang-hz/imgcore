import { describe, it, expect, vi, beforeEach } from 'vitest';
import { render, fireEvent } from '@testing-library/react';
import { FluentProvider, webLightTheme } from '@fluentui/react-components';
import { ControlPanel } from '../../components/panel/ControlPanel';
import { useOverrideStore } from '../../stores/useOverrideStore';
import { usePluginStore } from '../../stores/usePluginStore';
import type { ParamSchema } from '../../types/schema';

vi.mock('../../stores/usePluginStore', () => ({
  usePluginStore: vi.fn(),
}));

const schemas: Record<string, ParamSchema[]> = {
  op1: [
    { key: 'exposure', label: 'Exposure', type: 'f32', default_value: 0, min: -5, max: 5, step: 0.1, group: 'General' },
    { key: 'enable', label: 'Enable', type: 'bool', default_value: true, group: 'General' },
  ],
};

function renderPanel(nodeId: string, params: Record<string, unknown>, onParamChange = vi.fn()) {
  return render(
    <FluentProvider theme={webLightTheme}>
      <ControlPanel nodeId={nodeId} params={params} opId="op1" onParamChange={onParamChange} />
    </FluentProvider>,
  );
}

describe('ControlPanel 覆盖模式（审计 F03）', () => {
  beforeEach(() => {
    useOverrideStore.setState({ images: {}, activeImageId: null, enabled: false });
    vi.mocked(usePluginStore).mockImplementation(((selector: any) => selector({
      schemas,
      loadSchema: vi.fn(),
      selectedPluginId: null,
      plugins: [],
      categoryDefs: [],
      isLoading: false,
    })) as any);
  });

  it('覆盖模式开启时未覆盖参数行保持可编辑，编辑即创建覆盖', () => {
    useOverrideStore.setState({ enabled: true, activeImageId: 'img1' });
    const onParamChange = vi.fn();
    const { container } = renderPanel('node1', { exposure: 1.0 }, onParamChange);

    // 未覆盖参数行可编辑（修复前 disabled={inherited && overrideEnabled} 会禁用）
    const slider = container.querySelector('input[type="range"]')!;
    expect(slider).not.toBeDisabled();

    // 编辑 exposure → 创建该参数覆盖（首次修改 = 创建覆盖）
    fireEvent.change(slider, { target: { value: '2' } });
    expect(onParamChange).toHaveBeenCalledWith('exposure', 2);
    expect(useOverrideStore.getState().hasOverride('node1', 'img1', 'exposure')).toBe(true);
    expect(useOverrideStore.getState().getEffectiveValue('node1', 'img1', 'exposure', 0)).toBe(2);
  });

  it('覆盖按 (nodeId, imageId, key) 键控：其他节点/图片不受影响', () => {
    useOverrideStore.setState({ enabled: true, activeImageId: 'img1' });
    const { container } = renderPanel('node1', { exposure: 1.0 });
    const slider = container.querySelector('input[type="range"]')!;
    fireEvent.change(slider, { target: { value: '3' } });

    // 同一 key 在 node2 / img2 上无覆盖
    expect(useOverrideStore.getState().hasOverride('node2', 'img1', 'exposure')).toBe(false);
    expect(useOverrideStore.getState().hasOverride('node1', 'img2', 'exposure')).toBe(false);
    // 有效值回退到 base
    expect(useOverrideStore.getState().getEffectiveValue('node2', 'img1', 'exposure', 1.0)).toBe(1.0);
  });

  it('已创建覆盖时显示覆盖值', () => {
    useOverrideStore.setState({ enabled: true, activeImageId: 'img1' });
    useOverrideStore.getState().setOverride('node1', 'img1', 'exposure', 4.0, 1.0);
    const { container } = renderPanel('node1', { exposure: 1.0 });
    const slider = container.querySelector('input[type="range"]')!;
    expect(slider).toHaveProperty('value', '4');
  });

  it('未开启覆盖模式时参数直通且不写覆盖', () => {
    const onParamChange = vi.fn();
    const { container } = renderPanel('node1', { exposure: 1.0 }, onParamChange);
    const slider = container.querySelector('input[type="range"]')!;
    fireEvent.change(slider, { target: { value: '1.5' } });
    expect(onParamChange).toHaveBeenCalledWith('exposure', 1.5);
    expect(useOverrideStore.getState().hasOverride('node1', 'img1', 'exposure')).toBe(false);
  });
});
