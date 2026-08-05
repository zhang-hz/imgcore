import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest';
import { render, fireEvent } from '@testing-library/react';
import { PipelineToolbar } from '../../components/pipeline/PipelineToolbar';
import { usePipelineStore } from '../../stores/usePipelineStore';
import { useAppStore } from '../../stores/useAppStore';

vi.mock('../../stores/usePipelineStore', () => ({
  usePipelineStore: vi.fn(),
}));

vi.mock('../../stores/useAppStore', () => ({
  useAppStore: vi.fn(),
}));

/**
 * 审计 F15：预设保存/加载 UI 接线回归——
 * Save Preset → savePipelineAs(name)；Load Preset → loadPipeline(id)；
 * 取消 prompt 不触发动作；失败路径 alert 错误。
 */
describe('PipelineToolbar', () => {
  let actions: Record<string, ReturnType<typeof vi.fn>>;
  // window.prompt/alert 在 ts 的 Window 类型上无自有声明（继承自全局作用域），
  // spyOn 泛型以 any 表达——运行时对象即 window
  let promptSpy: ReturnType<typeof vi.spyOn<any, any>>;
  let alertSpy: ReturnType<typeof vi.spyOn<any, any>>;

  const mockStores = (overrides: Record<string, unknown> = {}) => {
    actions = {
      undo: vi.fn(), redo: vi.fn(), removeNode: vi.fn(), copyNode: vi.fn(),
      duplicateNode: vi.fn(), saveGraph: vi.fn(), savePipelineAs: vi.fn(),
      loadPipeline: vi.fn(), validate: vi.fn(),
    };
    const pipeline = { selectedNodeId: null, pipelineState: 'idle', ...actions, ...overrides };
    vi.mocked(usePipelineStore).mockImplementation(((selector: any) => selector(pipeline)) as any);
    vi.mocked(useAppStore).mockImplementation(((selector: any) => selector({ isDirty: false })) as any);
  };

  beforeEach(() => {
    mockStores();
    promptSpy = vi.spyOn(window, 'prompt').mockReturnValue(null);
    alertSpy = vi.spyOn(window, 'alert').mockImplementation(() => {});
  });

  afterEach(() => {
    promptSpy.mockRestore();
    alertSpy.mockRestore();
    vi.restoreAllMocks();
  });

  it('渲染工具栏与预设按钮（Save/Load Preset）', () => {
    const { getByTestId } = render(<PipelineToolbar />);
    expect(getByTestId('pipeline-toolbar')).toBeTruthy();
    expect(getByTestId('save-preset-button')).toBeTruthy();
    expect(getByTestId('load-preset-button')).toBeTruthy();
  });

  it('Save Preset：prompt 取名 → savePipelineAs(name)', () => {
    promptSpy.mockReturnValue('Trip 2026');
    const { getByTestId } = render(<PipelineToolbar />);

    fireEvent.click(getByTestId('save-preset-button'));

    expect(promptSpy).toHaveBeenCalledWith('Preset name:');
    expect(actions.savePipelineAs).toHaveBeenCalledWith('Trip 2026');
  });

  it('Load Preset：prompt 输入 ID → loadPipeline(id)', () => {
    promptSpy.mockReturnValue('preset-1');
    const { getByTestId } = render(<PipelineToolbar />);

    fireEvent.click(getByTestId('load-preset-button'));

    expect(promptSpy).toHaveBeenCalledWith('Preset ID:');
    expect(actions.loadPipeline).toHaveBeenCalledWith('preset-1');
  });

  it('取消 prompt 不触发任何动作', () => {
    const { getByTestId } = render(<PipelineToolbar />);

    fireEvent.click(getByTestId('save-preset-button'));
    fireEvent.click(getByTestId('load-preset-button'));

    expect(actions.savePipelineAs).not.toHaveBeenCalled();
    expect(actions.loadPipeline).not.toHaveBeenCalled();
  });

  it('保存/加载失败：alert 错误（不静默）', async () => {
    promptSpy.mockReturnValue('Trip 2026');
    actions.savePipelineAs.mockRejectedValue(new Error('save_error'));
    actions.loadPipeline.mockRejectedValue(new Error('preset_not_found'));
    const { getByTestId } = render(<PipelineToolbar />);

    fireEvent.click(getByTestId('save-preset-button'));
    await Promise.resolve();
    expect(alertSpy).toHaveBeenCalledWith(expect.stringContaining('save_error'));

    fireEvent.click(getByTestId('load-preset-button'));
    await Promise.resolve();
    expect(alertSpy).toHaveBeenCalledWith(expect.stringContaining('preset_not_found'));
  });

  it('原有 Save 按钮仍调用 saveGraph（回归）', () => {
    const { getByTestId, container } = render(<PipelineToolbar />);
    // Save 按钮（Save24Regular 图标，无 testid）——用 title 定位
    const saveBtn = container.querySelector('button[title="Save (Ctrl+S)"]') as HTMLButtonElement;
    fireEvent.click(saveBtn);
    expect(actions.saveGraph).toHaveBeenCalledTimes(1);
    expect(getByTestId('save-preset-button')).toBeTruthy();
  });
});
