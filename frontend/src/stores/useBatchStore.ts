import { create } from 'zustand';
import { subscribeWithSelector } from 'zustand/middleware';
import { immer } from 'zustand/middleware/immer';
import type { BatchJob, BatchItem, BatchItemState, BatchLogEntry, BatchId } from '../types/batch';

export interface BatchState {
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
}

const emptyPreset = {
  id: '',
  name: '',
  pipeline: { id: '', name: '', nodes: [], edges: [], createdAt: '', updatedAt: '' },
};

export const useBatchStore = create<BatchState>()(
  subscribeWithSelector(
    immer((set, get) => ({
      jobs: {} as Record<BatchId, BatchJob>,
      activeJobId: null as BatchId | null,
      logEntries: [] as BatchLogEntry[],
      isRunning: false,

      createJob: (name) => {
        const id = `batch_${Date.now()}`;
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
        const id = `batch_${Date.now()}`;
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
    })),
  ),
);
