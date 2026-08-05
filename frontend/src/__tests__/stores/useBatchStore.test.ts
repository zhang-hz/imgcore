import { describe, it, expect, vi, beforeEach } from 'vitest';
import { useBatchStore } from '../../stores/useBatchStore';
import { batchApi } from '../../api/batch';

// 模拟后端 API（避免真实 Tauri invoke）
vi.mock('../../api/batch', () => ({
  batchApi: {
    start: vi.fn().mockResolvedValue('batch-1'),
    status: vi.fn().mockResolvedValue({
      batch_id: '',
      state: 'idle',
      items: [],
      total: 0,
      done: 0,
      success: 0,
      failed: 0,
      stages: [],
    }),
    cancel: vi.fn().mockResolvedValue(undefined),
    pause: vi.fn().mockResolvedValue(undefined),
    resume: vi.fn().mockResolvedValue(undefined),
    retry: vi.fn().mockResolvedValue(undefined),
    params: vi.fn(),
  },
}));

describe('useBatchStore batch params (F11 camelCase 契约)', () => {
  beforeEach(() => {
    vi.clearAllMocks();
    useBatchStore.setState({ queue: [], params: { ...useBatchStore.getState().params } });
  });

  it('默认参数使用 camelCase 键（与后端 BatchParamsInput 一致）', () => {
    const params = useBatchStore.getState().params;
    expect(Object.keys(params).sort()).toEqual(['concurrency', 'onError', 'retryCount', 'retryDelaySec'].sort());
    expect(params.onError).toBe('pause');
    expect(params.retryCount).toBe(3);
    expect(params.retryDelaySec).toBe(5);
  });

  it('startBatchV2 发送 camelCase 键（snake_case 会被后端 serde 静默忽略）', async () => {
    const fileIds = ['f1', 'f2'];
    await useBatchStore.getState().startBatchV2('preset-1', fileIds);

    expect(batchApi.start).toHaveBeenCalledWith('preset-1', fileIds, expect.objectContaining({
      concurrency: 4,
      retryCount: 3,
      retryDelaySec: 5,
      onError: 'pause',
    }));
    const sent = vi.mocked(batchApi.start).mock.calls[0][2] as unknown as Record<string, unknown>;
    expect(sent).not.toHaveProperty('retry_count');
    expect(sent).not.toHaveProperty('retry_delay_sec');
    expect(sent).not.toHaveProperty('on_error');
  });

  it('updateParams 支持 camelCase 键更新', () => {
    useBatchStore.getState().updateParams({ retryCount: 1, onError: 'skip' });
    const params = useBatchStore.getState().params;
    expect(params.retryCount).toBe(1);
    expect(params.onError).toBe('skip');
    expect(params.retryDelaySec).toBe(5);
  });
});

// --- F10：onBatchProgress 真实状态/终态事件（修复前后端硬编码 running、
// elapsed=0、stages 空、无终态事件，导致 isPaused 被回滚、completed/cancelled
// 分支死代码） ---

describe('useBatchStore onBatchProgress (F10 事件契约)', () => {
  beforeEach(() => {
    vi.clearAllMocks();
    // 审计 F02：logs 镜像数组已删除（统一走 useLogStore），不再 setState
    useBatchStore.setState({
      queue: [],
      status: null,
      isRunning: false,
      isPaused: false,
    });
  });

  const runningPayload = {
    kind: 'batch_progress' as const,
    state: 'running',
    batch_id: 'b1',
    done: 2,
    total: 5,
    success: 2,
    failed: 0,
    current_file: 'f3',
    stages: [{ name: 'decode', state: 'done', progress: 1 }],
    elapsed_sec: 12,
    eta_sec: 30,
  };

  it('运行态：elapsed/stages/eta 采用事件真实值（不再被覆写为 0/空/null）', () => {
    useBatchStore.getState().onBatchProgress(runningPayload);
    const st = useBatchStore.getState().status!;
    expect(st.elapsed_sec).toBe(12);
    expect(st.eta_sec).toBe(30);
    expect(st.stages).toHaveLength(1);
    expect(st.stages[0].name).toBe('decode');
    expect(st.done).toBe(2);
    expect(st.total).toBe(5);
    expect(useBatchStore.getState().isRunning).toBe(true);
    expect(useBatchStore.getState().isPaused).toBe(false);
  });

  it('暂停态：paused 事件驱动 isPaused=true（不再被后续事件回滚）', () => {
    useBatchStore.getState().onBatchProgress({ ...runningPayload, state: 'paused', current_file: null });
    expect(useBatchStore.getState().isPaused).toBe(true);
    expect(useBatchStore.getState().isRunning).toBe(true);
    // 后续 running 事件按后端真实状态更新——若后端补发 running（恢复），
    // isPaused 正确复位；不再是"每事件必回滚"
    useBatchStore.getState().onBatchProgress({ ...runningPayload, state: 'running' });
    expect(useBatchStore.getState().isPaused).toBe(false);
  });

  it('completed 终态：isRunning 复位、队列项按 item_statuses 标注 success', () => {
    useBatchStore.setState({
      queue: [
        { file_id: 'f1', file_name: 'f1.png', status: 'processing', progress: 0.5 },
        { file_id: 'f2', file_name: 'f2.png', status: 'processing', progress: 0.5 },
      ],
    });
    useBatchStore.getState().onBatchProgress({
      ...runningPayload,
      state: 'completed',
      done: 2,
      total: 2,
      success: 2,
      failed: 0,
      current_file: null,
      elapsed_sec: 45,
      eta_sec: null,
      item_statuses: [
        { file_id: 'f1', status: 'done' },
        { file_id: 'f2', status: 'done' },
      ],
    });
    expect(useBatchStore.getState().isRunning).toBe(false);
    expect(useBatchStore.getState().isPaused).toBe(false);
    const queue = useBatchStore.getState().queue;
    expect(queue[0].status).toBe('success');
    expect(queue[0].progress).toBe(100);
    expect(queue[1].status).toBe('success');
  });

  it('cancelled 终态：isRunning 复位、已完成项 success、未完成项 error（可重试）', () => {
    useBatchStore.setState({
      queue: [
        { file_id: 'f1', file_name: 'f1.png', status: 'processing', progress: 0.5 },
        { file_id: 'f2', file_name: 'f2.png', status: 'pending', progress: 0 },
      ],
    });
    useBatchStore.getState().onBatchProgress({
      ...runningPayload,
      state: 'cancelled',
      done: 1,
      total: 2,
      success: 1,
      failed: 0,
      current_file: null,
      elapsed_sec: 20,
      eta_sec: null,
      item_statuses: [{ file_id: 'f1', status: 'done' }],
    });
    expect(useBatchStore.getState().isRunning).toBe(false);
    const queue = useBatchStore.getState().queue;
    expect(queue[0].status).toBe('success'); // 已完成项保留
    expect(queue[1].status).toBe('error'); // 未完成项 → 可重试
  });

  it('item_statuses 逐文件标注失败项为 error（不再只按 current_file 猜测）', () => {
    useBatchStore.setState({
      queue: [{ file_id: 'f1', file_name: 'f1.png', status: 'processing', progress: 0.5 }],
    });
    useBatchStore.getState().onBatchProgress({
      ...runningPayload,
      current_file: null,
      item_statuses: [{ file_id: 'f1', status: 'failed' }],
    });
    expect(useBatchStore.getState().queue[0].status).toBe('error');
  });
});
