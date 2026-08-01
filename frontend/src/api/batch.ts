import { api } from './client';
import type { BatchParams, BatchFullStatus } from '../types/api';

export const batchApi = {
  start: (presetId: string, fileIds: string[], params: BatchParams) =>
    api.invoke<string>('batch_start', { req: { presetId, fileIds, params } }),
  cancel: (batchId?: string) =>
    api.invoke<void>('batch_cancel', { batchId }),
  pause: (batchId?: string) =>
    api.invoke<void>('batch_pause', { batchId }),
  resume: (batchId?: string) =>
    api.invoke<void>('batch_resume', { batchId }),
  status: (batchId?: string) =>
    api.invoke<BatchFullStatus>('batch_status', { batchId }),
  retry: (batchId: string, fileIds: string[]) =>
    api.invoke<void>('batch_retry', { batchId, fileIds }),
  params: () =>
    api.invoke<{ concurrency: number; retry_count: number; retry_delay_sec: number; on_error: string }>('batch_params'),
};
