import { api } from './client';
import type { BatchParams, BatchFullStatus } from '../types/api';

export const batchApi = {
  start: (presetId: string, fileIds: string[], params: BatchParams) =>
    api.invoke<string>('batch.start', { req: { presetId, fileIds, params } }),
  cancel: (batchId?: string) =>
    api.invoke<void>('batch.cancel', { batchId }),
  pause: (batchId?: string) =>
    api.invoke<void>('batch.pause', { batchId }),
  resume: (batchId?: string) =>
    api.invoke<void>('batch.resume', { batchId }),
  status: (batchId?: string) =>
    api.invoke<BatchFullStatus>('batch.status', { batchId }),
  retry: (batchId: string, fileIds: string[]) =>
    api.invoke<void>('batch.retry', { batchId, fileIds }),
  params: () =>
    api.invoke<{ concurrency: number; retry_count: number; retry_delay_sec: number; on_error: string }>('batch.params'),
};
