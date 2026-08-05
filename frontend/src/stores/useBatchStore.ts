import { create } from 'zustand';
import { subscribeWithSelector } from 'zustand/middleware';
import { immer } from 'zustand/middleware/immer';
import type { BatchParams, BatchFullStatus, BatchItemStatus } from '../types/api';
import type { BackendLogEntry } from '../types/events';
import { batchApi } from '../api/batch';
import { useLogStore } from './useLogStore';
import type { LogEntry } from '../types/log';

// 时间线条目统一走 types/log.ts（统一日志通道 useLogStore，见 F02——
// 本 store 不再维护镜像的 s.logs 数组）
type TimelineEntry = LogEntry;

export interface BatchState {
  // 批处理状态（batch API 驱动，V1 前端模拟批处理子系统已删除——
  // 审计 F02：jobs/createJob/addToQueue/startBatch/... 仅测试引用）
  queue: BatchItemStatus[];
  status: BatchFullStatus | null;
  params: BatchParams;
  isRunning: boolean;
  isPaused: boolean;
  isLoading: boolean;
  error: string | null;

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
    item_statuses?: { file_id: string; status: 'done' | 'failed' }[];
    logs?: BackendLogEntry[];
  }) => void;
  addLog: (entry: Omit<LogEntry, 'ts' | 'source'> & { source?: 'frontend' | 'backend' }) => void;
}

// 空 preset → 后端 Uuid::nil() → 从 active_pipeline 派生（spec §9）
const UuidNil = '00000000-0000-0000-0000-000000000000';

// 键名与后端 BatchParamsInput（camelCase）一致（F11）
const DEFAULT_PARAMS: BatchParams = {
  concurrency: 4,
  retryCount: 3,
  retryDelaySec: 5,
  onError: 'pause',
};

export const useBatchStore = create<BatchState>()(
  subscribeWithSelector(
    immer((set, get) => ({
      // --- state ---
      queue: [],
      status: null,
      params: { ...DEFAULT_PARAMS },
      isRunning: false,
      isPaused: false,
      isLoading: false,
      error: null,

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
        s.isRunning = false;
        s.isPaused = false;
      }),

      onBatchProgress: (payload) => {
        // T4b（spec §16）：batch_progress.logs 增量 → 统一日志 store
        // （snake_case → camelCase，source=backend，与 log_entry 事件同一映射；
        // useLogStore.addMany 按指纹去重——三通道重复投递安全，F10/F16）
        const logs = payload.logs ?? [];
        if (logs.length > 0) {
          useLogStore.getState().addMany(logs.map((l) => ({
            ts: l.ts, source: 'backend' as const, level: l.level, code: l.code, message: l.message,
            batchId: l.batch_id, fileId: l.file_id, executionId: l.execution_id,
            nodeId: l.node_id, durationMs: l.duration_ms,
          })));
        }
        set((s) => {
          // 状态驱动：running/paused → 进行中；completed/cancelled 终态 →
          // 复位 isRunning/isPaused（F10——修复后后端发送真实状态与终态
          // 事件，不再被硬编码 running 回滚）
          const isRunning = payload.state === 'running' || payload.state === 'paused';
          const isPaused = payload.state === 'paused';
          const terminal = payload.state === 'completed' || payload.state === 'cancelled';
          s.isRunning = isRunning;
          s.isPaused = isPaused;

          const batchState = payload.state as BatchFullStatus['state'];
          const eta = payload.eta_sec ?? undefined;
          const stages = (payload.stages ?? []) as BatchFullStatus['stages'];

          // Update status（elapsed_sec/stages/eta 直接采用事件真实值——
          // 修复前被后端 stub 覆写为 0/空/null）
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

          // 队列项真实状态标注：item_statuses（后端逐文件快照）优先；
          // current_file 兜底（进行中 / 终态下按终态处理）；终态未标注项
          // 按取消/完成处理。progress 为 0-100 百分比（BatchQueueRow
          // Math.round + '%' 渲染约定）。
          const statusMap = new Map(
            (payload.item_statuses ?? []).map((x) => [x.file_id, x.status]),
          );
          for (const it of s.queue) {
            const st = statusMap.get(it.file_id);
            if (st === 'done') {
              it.status = 'success';
              it.progress = 100;
            } else if (st === 'failed') {
              it.status = 'error';
            } else if (it.file_id === payload.current_file) {
              if (terminal) {
                it.status = payload.state === 'completed' ? 'success' : 'error';
                if (payload.state === 'completed') it.progress = 100;
              } else {
                it.status = 'processing';
              }
            } else if (terminal) {
              // 终态未标注项：完成批不应有遗漏（防御）；取消批 → error（可重试）
              it.status = 'error';
            }
          }
          // 事件中的文件不在队列 → 补全（保持既有行为）
          if (payload.current_file && !s.queue.some((i) => i.file_id === payload.current_file)) {
            s.queue.push({
              file_id: payload.current_file,
              file_name: payload.current_file,
              status: 'processing' as const,
              progress: payload.total > 0 ? (payload.done / payload.total) * 100 : 0,
            });
          }
        });
      },

      addLog: (entry) => {
        // 统一日志通道（F02：不再维护本 store 的镜像 logs 数组，无订阅者）
        const full: TimelineEntry = { ...entry, ts: Date.now(), source: entry.source ?? 'frontend' };
        useLogStore.getState().add(full);
      },
    })),
  ),
);
