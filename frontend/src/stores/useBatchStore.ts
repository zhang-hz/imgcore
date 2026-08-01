import { create } from 'zustand';
import { subscribeWithSelector } from 'zustand/middleware';
import { immer } from 'zustand/middleware/immer';
import type { BatchJob, BatchItem, BatchItemState, BatchLogEntry, BatchId } from '../types/batch';
import type { BatchParams, BatchFullStatus, BatchItemStatus } from '../types/api';
import type { BackendLogEntry } from '../types/events';
import { batchApi } from '../api/batch';
import { useLogStore } from './useLogStore';
import type { LogEntry } from '../types/log';

// V2 时间线条目已迁移到统一日志类型（types/log.ts）；保留别名以减少改动面
type TimelineEntry = LogEntry;

export interface BatchState {
  // --- V1 properties (kept for backward compatibility) ---
  jobs: Record<BatchId, BatchJob>;
  activeJobId: BatchId | null;
  logEntries: BatchLogEntry[];
  isRunning: boolean;

  createJob: (name: string) => BatchId;
  addItems: (jobId: BatchId, items: BatchItem[]) => void;
  removeJob: (jobId: BatchId) => void;
  setActiveJob: (jobId: BatchId | null) => void;
  updateItemState: (jobId: BatchId, itemId: string, state: BatchItemState, error?: string) => void;
  updateJobState: (jobId: BatchId, state: BatchJob['state']) => void;
  incrementCompleted: (jobId: BatchId) => void;
  incrementFailed: (jobId: BatchId) => void;

  addToQueue: (name: string, items: BatchItem[]) => BatchId;
  removeFromQueue: (jobId: BatchId) => void;
  startBatch: (jobId: BatchId) => void;
  pauseBatch: (jobId: BatchId) => void;
  cancelBatch: (jobId: BatchId) => void;
  retryFailed: (jobId: BatchId) => void;
  clearCompleted: (jobId: BatchId) => void;

  addLogEntry: (entry: BatchLogEntry) => void;
  clearLog: () => void;
  setIsRunning: (running: boolean) => void;
  getActiveJob: () => BatchJob | null;
  getJobProgress: (jobId: BatchId) => { done: number; total: number; success: number; failed: number };

  // --- V2 properties (batch API + timeline log) ---
  queue: BatchItemStatus[];
  status: BatchFullStatus | null;
  params: BatchParams;
  isPaused: boolean;
  isLoading: boolean;
  error: string | null;
  logs: LogEntry[];

  loadStatus: () => Promise<void>;
  startBatchV2: (presetId: string, fileIds: string[]) => Promise<void>;
  pauseBatchV2: () => Promise<void>;
  resumeBatch: () => Promise<void>;
  cancelBatchV2: () => Promise<void>;
  retryItems: (fileIds: string[]) => Promise<void>;
  updateParams: (params: Partial<BatchParams>) => void;
  clearQueue: () => void;
  onBatchProgress: (payload: {
    state: string; done: number; total: number;
    success: number; failed: number; current_file: string | null;
    elapsed_sec: number; eta_sec: number | null; batch_id?: string;
    stages: { name: string; state: string; progress: number }[];
    logs?: BackendLogEntry[];
  }) => void;
  addLog: (entry: Omit<LogEntry, 'ts' | 'source'> & { source?: 'frontend' | 'backend' }) => void;
}

// 空 preset → 后端 Uuid::nil() → 从 active_pipeline 派生（spec §9）
const UuidNil = '00000000-0000-0000-0000-000000000000';

const emptyPreset = {
  id: '',
  name: '',
  pipeline: { id: '', name: '', nodes: [], edges: [], createdAt: '', updatedAt: '' },
};

const DEFAULT_PARAMS: BatchParams = {
  concurrency: 4,
  retry_count: 3,
  retry_delay_sec: 5,
  on_error: 'pause',
};

export const useBatchStore = create<BatchState>()(
  subscribeWithSelector(
    immer((set, get) => ({
      // --- V1 state ---
      jobs: {} as Record<BatchId, BatchJob>,
      activeJobId: null as BatchId | null,
      logEntries: [] as BatchLogEntry[],
      isRunning: false,

      // --- V1 methods ---
      createJob: (name) => {
        const id = `batch_${Date.now()}_${Math.random().toString(36).slice(2, 6)}`;
        set((s) => {
          s.jobs[id] = {
            id,
            name,
            preset: { ...emptyPreset, pipeline: { ...emptyPreset.pipeline } },
            items: [],
            state: 'idle',
            createdAt: new Date().toISOString(),
            totalItems: 0,
            completedItems: 0,
            failedItems: 0,
          };
          s.activeJobId = id;
        });
        return id;
      },

      addItems: (jobId, items) =>
        set((s) => {
          const job = s.jobs[jobId];
          if (job) {
            job.items.push(...items);
            job.totalItems = job.items.length;
          }
        }),

      removeJob: (jobId) =>
        set((s) => {
          delete s.jobs[jobId];
          if (s.activeJobId === jobId) s.activeJobId = null;
        }),

      setActiveJob: (jobId) => set((s) => { s.activeJobId = jobId; }),

      updateItemState: (jobId, itemId, state, error) =>
        set((s) => {
          const job = s.jobs[jobId];
          if (!job) return;
          const item = job.items.find((i) => i.id === itemId);
          if (!item) return;
          item.state = state;
          if (error !== undefined) item.error = error;
          if (state === 'processing') item.startedAt = Date.now();
          if (state === 'done' || state === 'failed') item.completedAt = Date.now();
        }),

      updateJobState: (jobId, state) =>
        set((s) => { const job = s.jobs[jobId]; if (job) job.state = state; }),

      incrementCompleted: (jobId) =>
        set((s) => { const job = s.jobs[jobId]; if (job) job.completedItems += 1; }),

      incrementFailed: (jobId) =>
        set((s) => { const job = s.jobs[jobId]; if (job) job.failedItems += 1; }),

      addToQueue: (name, items) => {
        const id = `batch_${Date.now()}_${Math.random().toString(36).slice(2, 6)}`;
        set((s) => {
          s.jobs[id] = {
            id,
            name,
            preset: { ...emptyPreset, pipeline: { ...emptyPreset.pipeline } },
            items: items.map((item) => ({ ...item, state: 'queued' as BatchItemState })),
            state: 'idle',
            createdAt: new Date().toISOString(),
            totalItems: items.length,
            completedItems: 0,
            failedItems: 0,
          };
          s.activeJobId = id;
        });
        return id;
      },

      removeFromQueue: (jobId) =>
        set((s) => {
          delete s.jobs[jobId];
          if (s.activeJobId === jobId) s.activeJobId = null;
        }),

      startBatch: (jobId) =>
        set((s) => {
          const job = s.jobs[jobId];
          if (job) {
            job.state = 'running';
            s.isRunning = true;
          }
        }),

      pauseBatch: (jobId) =>
        set((s) => {
          const job = s.jobs[jobId];
          if (job) {
            job.state = 'paused';
            s.isRunning = false;
          }
        }),

      cancelBatch: (jobId) =>
        set((s) => {
          const job = s.jobs[jobId];
          if (!job) return;
          job.state = 'cancelled';
          for (const item of job.items) {
            if (item.state === 'queued' || item.state === 'processing') {
              item.state = 'cancelled';
            }
          }
          s.isRunning = false;
        }),

      retryFailed: (jobId) =>
        set((s) => {
          const job = s.jobs[jobId];
          if (!job) return;
          let retryCount = 0;
          for (const item of job.items) {
            if (item.state === 'failed') {
              item.state = 'queued';
              item.error = undefined;
              item.completedAt = undefined;
              retryCount++;
            }
          }
          job.failedItems -= retryCount;
        }),

      clearCompleted: (jobId) =>
        set((s) => {
          const job = s.jobs[jobId];
          if (!job) return;
          const remaining = job.items.filter(
            (i) => i.state !== 'done' && i.state !== 'cancelled',
          );
          job.items = remaining;
          job.completedItems = 0;
          job.failedItems = remaining.filter((i) => i.state === 'failed').length;
          job.totalItems = remaining.length;
        }),

      addLogEntry: (entry) =>
        set((s) => {
          s.logEntries.push(entry);
          if (s.logEntries.length > 1000) {
            s.logEntries.splice(0, s.logEntries.length - 1000);
          }
        }),

      clearLog: () => set((s) => { s.logEntries = []; }),

      setIsRunning: (running) => set((s) => { s.isRunning = running; }),

      getActiveJob: () => {
        const { jobs, activeJobId } = get();
        return activeJobId ? (jobs[activeJobId] ?? null) : null;
      },

      getJobProgress: (jobId) => {
        const job = get().jobs[jobId];
        if (!job) return { done: 0, total: 0, success: 0, failed: 0 };
        return {
          done: job.completedItems + job.failedItems,
          total: job.totalItems,
          success: job.completedItems,
          failed: job.failedItems,
        };
      },

      // --- V2 state ---
      queue: [],
      status: null,
      params: { ...DEFAULT_PARAMS },
      isPaused: false,
      isLoading: false,
      error: null,
      logs: [],

      // --- V2 methods ---
      loadStatus: async () => {
        set((s) => { s.isLoading = true; s.error = null; });
        try {
          const status = await batchApi.status();
          set((s) => {
            s.status = status;
            s.queue = status.items;
            s.isRunning = status.state === 'running';
            s.isPaused = status.state === 'paused';
            s.isLoading = false;
          });
        } catch {
          set((s) => { s.isLoading = false; s.error = 'Failed to load batch status'; });
        }
      },

      startBatchV2: async (presetId, fileIds) => {
        set((s) => {
          s.isRunning = true;
          s.isPaused = false;
        });
        try {
          await batchApi.start(presetId || UuidNil, fileIds, get().params);
          const entry: TimelineEntry = { ts: Date.now(), source: 'frontend', level: 'info', code: 'batch_started', message: `Batch started (${fileIds.length} files)` };
          useLogStore.getState().add(entry);
          set((s) => { s.logs = [...s.logs.slice(-999), entry]; });
        } catch (e) {
          set((s) => { s.isRunning = false; });
          throw e;
        }
      },

      pauseBatchV2: async () => {
        try {
          await batchApi.pause();
          set((s) => { s.isPaused = true; });
          const entry: TimelineEntry = { ts: Date.now(), source: 'frontend', level: 'info', code: 'batch_paused', message: 'Batch paused' };
          useLogStore.getState().add(entry);
          set((s) => { s.logs = [...s.logs.slice(-999), entry]; });
        } catch (e) {
          console.error('pauseBatchV2 failed:', e);
          throw e;
        }
      },

      resumeBatch: async () => {
        try {
          await batchApi.resume();
          set((s) => { s.isPaused = false; });
          const entry: TimelineEntry = { ts: Date.now(), source: 'frontend', level: 'info', code: 'batch_resumed', message: 'Batch resumed' };
          useLogStore.getState().add(entry);
          set((s) => { s.logs = [...s.logs.slice(-999), entry]; });
        } catch (e) {
          console.error('resumeBatch failed:', e);
          throw e;
        }
      },

      cancelBatchV2: async () => {
        try {
          await batchApi.cancel();
          set((s) => {
            s.isRunning = false;
            s.isPaused = false;
            s.queue = [];
            s.status = null;
          });
          const entry: TimelineEntry = { ts: Date.now(), source: 'frontend', level: 'info', code: 'batch_cancelled', message: 'Batch cancelled' };
          useLogStore.getState().add(entry);
          set((s) => { s.logs = [...s.logs.slice(-999), entry]; });
        } catch (e) {
          console.error('cancelBatchV2 failed:', e);
          throw e;
        }
      },

      retryItems: async (fileIds) => {
        try {
          const st = get().status;
          if (!st) return;
          await batchApi.retry(st.batch_id, fileIds);
          const entry: TimelineEntry = { ts: Date.now(), source: 'frontend', level: 'info', code: 'batch_retry', message: `Retrying ${fileIds.length} file(s)` };
          useLogStore.getState().add(entry);
          set((s) => { s.logs = [...s.logs.slice(-999), entry]; });
        } catch (e) {
          console.error('retryItems failed:', e);
          throw e;
        }
      },

      updateParams: (params) => set((s) => {
        s.params = { ...s.params, ...params };
      }),

      clearQueue: () => set((s) => {
        s.queue = [];
        s.status = null;
        s.logs = [];
        s.isRunning = false;
        s.isPaused = false;
      }),

      onBatchProgress: (payload) => {
        // T4b（spec §16）：batch_progress.logs 增量 → 统一日志 store
        // （snake_case → camelCase，source=backend，与 log_entry 事件同一映射）
        const logs = payload.logs ?? [];
        if (logs.length > 0) {
          useLogStore.getState().addMany(logs.map((l) => ({
            ts: l.ts, source: 'backend' as const, level: l.level, code: l.code, message: l.message,
            batchId: l.batch_id, fileId: l.file_id, executionId: l.execution_id,
            nodeId: l.node_id, durationMs: l.duration_ms,
          })));
        }
        set((s) => {
          const isRunning = payload.state === 'running' || payload.state === 'paused';
          const isPaused = payload.state === 'paused';
          s.isRunning = isRunning;
          s.isPaused = isPaused;

          const batchState = payload.state as BatchFullStatus['state'];
          const eta = payload.eta_sec ?? undefined;
          const stages = (payload.stages ?? []) as BatchFullStatus['stages'];

          // Update status
          if (s.status) {
            s.status.state = batchState;
            s.status.done = payload.done;
            s.status.total = payload.total;
            s.status.success = payload.success;
            s.status.failed = payload.failed;
            s.status.elapsed_sec = payload.elapsed_sec;
            s.status.eta_sec = eta;
            s.status.stages = stages;
          } else {
            s.status = {
              batch_id: payload.batch_id ?? '',
              state: batchState,
              items: s.queue,
              total: payload.total,
              done: payload.done,
              success: payload.success,
              failed: payload.failed,
              elapsed_sec: payload.elapsed_sec,
              eta_sec: eta,
              stages,
            };
          }

          // Update queue items if current_file is provided
          if (payload.current_file) {
            const fileId = payload.current_file;
            const existingIdx = s.queue.findIndex(i => i.file_id === fileId);
            if (existingIdx >= 0) {
              const progress = payload.total > 0 ? (payload.done / payload.total) * 100 : 0;
              s.queue[existingIdx].progress = progress;
              if (payload.state === 'completed') s.queue[existingIdx].status = 'success';
              else if (payload.state === 'cancelled' || payload.state === 'error') s.queue[existingIdx].status = 'error';
              else s.queue[existingIdx].status = 'processing';
            } else {
              s.queue.push({
                file_id: fileId,
                file_name: fileId,
                status: 'processing' as const,
                progress: payload.total > 0 ? (payload.done / payload.total) * 100 : 0,
              });
            }
          }
        });
      },

      addLog: (entry) => {
        const full: TimelineEntry = { ...entry, ts: Date.now(), source: entry.source ?? 'frontend' };
        useLogStore.getState().add(full);
        set((s) => { s.logs = [...s.logs.slice(-999), full]; });
      },
    })),
  ),
);
