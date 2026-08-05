import { describe, it, expect, vi, beforeEach } from 'vitest';
import { render, fireEvent, screen } from '@testing-library/react';
import { BatchControls } from '../../components/batch/BatchControls';
import { useBatchStore } from '../../stores/useBatchStore';
import { usePipelineStore } from '../../stores/usePipelineStore';

vi.mock('../../stores/useBatchStore', () => ({
  useBatchStore: Object.assign(vi.fn(), { getState: vi.fn() }),
}));

vi.mock('../../stores/usePipelineStore', () => ({
  usePipelineStore: vi.fn(),
}));

const baseParams = { concurrency: 4, retryCount: 3, retryDelaySec: 5, onError: 'pause' as const };

function mockStores(params = baseParams, pipelineId: string | null = 'p1', pipelineName = 'My Pipeline') {
  const updateParams = vi.fn();
  const addLog = vi.fn();
  const startBatchV2 = vi.fn();
  vi.mocked(useBatchStore).mockImplementation(((selector: any) => selector({
    params,
    isRunning: false,
    isPaused: false,
    queue: [{ file_id: 'f1', file_name: 'a.jpg', status: 'pending', progress: 0 }],
    startBatchV2,
    updateParams,
  })) as any);
  vi.mocked(useBatchStore.getState).mockReturnValue({
    queue: [{ file_id: 'f1', file_name: 'a.jpg', status: 'pending', progress: 0 }],
    params,
    updateParams,
    addLog,
  } as any);
  vi.mocked(usePipelineStore).mockImplementation(((selector: any) => selector({
    pipelineId,
    pipelineName,
  })) as any);
  return { updateParams, addLog, startBatchV2 };
}

describe('BatchControls（审计 F04/F07）', () => {
  beforeEach(() => {
    vi.clearAllMocks();
  });

  it('Apply to All 真实应用参数：写入 store 并记录带参数明细的日志', () => {
    const { updateParams, addLog } = mockStores();
    render(<BatchControls />);
    fireEvent.click(screen.getByTestId('apply-to-all'));

    expect(updateParams).toHaveBeenCalledWith({
      concurrency: 4,
      retryCount: 3,
      onError: 'pause',
    });
    expect(addLog).toHaveBeenCalledWith(expect.objectContaining({
      level: 'info',
      code: 'settings_applied',
    }));
    const entry = addLog.mock.calls[0][0] as { message: string };
    expect(entry.message).toContain('concurrency=4');
    expect(entry.message).toContain('retryCount=3');
    expect(entry.message).toContain('onError=pause');
  });

  it('Retry 输入使用 camelCase 参数键（snake_case 修正：retry_count → retryCount）', () => {
    const { updateParams } = mockStores();
    const { container } = render(<BatchControls />);
    // Fluent Label 不关联控件，按 DOM 顺序取输入框（Concurrency, Retry）
    const inputs = container.querySelectorAll('input[type="number"]');
    fireEvent.change(inputs[1], { target: { value: '7' } });

    expect(updateParams).toHaveBeenCalledWith({ retryCount: 7 });
    // 不得出现 snake_case 键
    expect(updateParams.mock.calls[0][0]).not.toHaveProperty('retry_count');
  });

  it('On Error 使用 camelCase 参数键（on_error → onError）', () => {
    const { updateParams } = mockStores();
    const { container } = render(<BatchControls />);
    // select 顺序：On Error, Preset, Override
    const selects = container.querySelectorAll('select');
    fireEvent.change(selects[0], { target: { value: 'skip' } });

    expect(updateParams).toHaveBeenCalledWith({ onError: 'skip' });
    expect(updateParams.mock.calls[0][0]).not.toHaveProperty('on_error');
  });

  it('Concurrency 输入使用 camelCase 参数键', () => {
    const { updateParams } = mockStores();
    const { container } = render(<BatchControls />);
    const inputs = container.querySelectorAll('input[type="number"]');
    fireEvent.change(inputs[0], { target: { value: '8' } });
    expect(updateParams).toHaveBeenCalledWith({ concurrency: 8 });
  });

  it('Preset 下拉展示当前管线（真实数据）', () => {
    mockStores(baseParams, 'p1', 'My Pipeline');
    const { container } = render(<BatchControls />);
    const selects = container.querySelectorAll('select');
    expect(selects[1]).toHaveProperty('value', 'current');
    expect(screen.getByText('My Pipeline')).toBeDefined();
  });

  it('无管线时 Preset 显示 Default', () => {
    mockStores(baseParams, null, 'Untitled');
    const { container } = render(<BatchControls />);
    const selects = container.querySelectorAll('select');
    expect(selects[1]).toHaveProperty('value', 'default');
    expect(screen.getByText('Default')).toBeDefined();
  });
});
