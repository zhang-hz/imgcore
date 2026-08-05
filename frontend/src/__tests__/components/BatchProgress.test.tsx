import { describe, it, expect, vi } from 'vitest';
import { render, fireEvent } from '@testing-library/react';
import { BatchProgress } from '../../components/batch/BatchProgress';
import { useBatchStore } from '../../stores/useBatchStore';

vi.mock('../../stores/useBatchStore', () => ({
  useBatchStore: vi.fn(),
}));

/** 构造 store mock 选择器对象：actions 可被测试持有并断言点击接线。 */
function mockStore(overrides: Record<string, unknown>, actions: Record<string, ReturnType<typeof vi.fn>>) {
  const store = {
    status: null, queue: [], isRunning: false, isPaused: false,
    ...actions, ...overrides,
  };
  vi.mocked(useBatchStore).mockImplementation((selector: any) => selector(store));
  return store;
}

describe('BatchProgress', () => {
  it('renders progress section', () => {
    mockStore({}, {
      startBatchV2: vi.fn(), pauseBatchV2: vi.fn(), resumeBatch: vi.fn(), cancelBatchV2: vi.fn(),
    });
    const { getByTestId } = render(<BatchProgress />);
    expect(getByTestId('batch-progress')).toBeTruthy();
  });

  it('shows stats cards with testids', () => {
    const actions = {
      startBatchV2: vi.fn(), pauseBatchV2: vi.fn(), resumeBatch: vi.fn(), cancelBatchV2: vi.fn(),
    };
    mockStore({
      status: { batch_id: 'b1', state: 'running', items: [], total: 10, done: 3,
               success: 2, failed: 0, elapsed_sec: 10, eta_sec: 20, stages: [] },
      queue: [], isRunning: true, isPaused: false,
    }, actions);
    const { getByTestId } = render(<BatchProgress />);
    expect(getByTestId('batch-stat-completed')).toBeTruthy();
    expect(getByTestId('batch-stat-pending')).toBeTruthy();
  });

  it('processing/pending 按 queue 真实逐项状态计算（审计 F04）', () => {
    const actions = {
      startBatchV2: vi.fn(), pauseBatchV2: vi.fn(), resumeBatch: vi.fn(), cancelBatchV2: vi.fn(),
    };
    mockStore({
      status: { batch_id: 'b1', state: 'running', items: [], total: 5, done: 3,
               success: 2, failed: 1, elapsed_sec: 10, eta_sec: 20, stages: [] },
      queue: [
        { file_id: 'f1', file_name: 'a.jpg', status: 'success', progress: 100 },
        { file_id: 'f2', file_name: 'b.jpg', status: 'error', progress: 100 },
        { file_id: 'f3', file_name: 'c.jpg', status: 'processing', progress: 50 },
        { file_id: 'f4', file_name: 'd.jpg', status: 'pending', progress: 0 },
        { file_id: 'f5', file_name: 'e.jpg', status: 'pending', progress: 0 },
      ],
      isRunning: true, isPaused: false,
    }, actions);
    const { getByTestId } = render(<BatchProgress />);
    // processing = 正在处理中的文件数（1 个），pending = 未开始（2 个）
    const processingCard = getByTestId('batch-stat-processing');
    const pendingCard = getByTestId('batch-stat-pending');
    expect(processingCard.textContent).toContain('1');
    expect(pendingCard.textContent).toContain('2');
    // completed/failed 以后端累计为准
    expect(getByTestId('batch-stat-completed').textContent).toContain('2');
    expect(getByTestId('batch-stat-failed').textContent).toContain('1');
  });

  it('展示数值与进度条宽度（审计 F28：旧测试只查 testid）', () => {
    const actions = {
      startBatchV2: vi.fn(), pauseBatchV2: vi.fn(), resumeBatch: vi.fn(), cancelBatchV2: vi.fn(),
    };
    mockStore({
      status: { batch_id: 'b1', state: 'running', items: [], total: 10, done: 3,
               success: 2, failed: 0, elapsed_sec: 10, eta_sec: 20, stages: [] },
      queue: [], isRunning: true, isPaused: false,
    }, actions);
    const { container, getByTestId } = render(<BatchProgress />);

    // 统计卡数值：completed=后端 success(2)，failed=后端 failed(0)
    expect(getByTestId('batch-stat-completed').textContent).toContain('2');
    expect(getByTestId('batch-stat-failed').textContent).toContain('0');
    // 进度信息：done/total 文本（3/10 files）
    expect(getByTestId('batch-progress').textContent).toContain('3/10 files');
    // 进度条填充宽度 = done/total = 30%
    const fill = container.querySelector('[style*="width:"]');
    expect(fill).toBeTruthy();
    expect((fill as HTMLElement).style.width).toBe('30%');
  });

  it('shows pause button when running', () => {
    const actions = {
      startBatchV2: vi.fn(), pauseBatchV2: vi.fn(), resumeBatch: vi.fn(), cancelBatchV2: vi.fn(),
    };
    mockStore({ isRunning: true, isPaused: false }, actions);
    const { getByTestId } = render(<BatchProgress />);
    expect(getByTestId('batch-pause')).toBeTruthy();
  });

  it('pause/resume/stop 按钮点击触发对应 store 动作（审计 F28）', () => {
    const actions = {
      startBatchV2: vi.fn(), pauseBatchV2: vi.fn(), resumeBatch: vi.fn(), cancelBatchV2: vi.fn(),
    };
    // running 态：Pause + Stop（每个阶段先卸载上一实例，避免同 document 多实例）
    mockStore({ status: null, queue: [], isRunning: true, isPaused: false }, actions);
    const first = render(<BatchProgress />);
    fireEvent.click(first.getByTestId('batch-pause'));
    expect(actions.pauseBatchV2).toHaveBeenCalledTimes(1);
    fireEvent.click(first.getByTestId('batch-stop'));
    expect(actions.cancelBatchV2).toHaveBeenCalledTimes(1);
    first.unmount();

    // paused 态：Resume + Stop
    mockStore({ status: null, queue: [], isRunning: true, isPaused: true }, actions);
    const second = render(<BatchProgress />);
    fireEvent.click(second.getByTestId('batch-resume'));
    expect(actions.resumeBatch).toHaveBeenCalledTimes(1);
    fireEvent.click(second.getByTestId('batch-stop'));
    expect(actions.cancelBatchV2).toHaveBeenCalledTimes(2);
    second.unmount();

    // 非运行非暂停：Stop 禁用（不触发动作）
    mockStore({ status: null, queue: [], isRunning: false, isPaused: false }, actions);
    const third = render(<BatchProgress />);
    expect((third.getByTestId('batch-stop') as HTMLButtonElement).disabled).toBe(true);
    fireEvent.click(third.getByTestId('batch-stop'));
    expect(actions.cancelBatchV2).toHaveBeenCalledTimes(2);
  });
});
