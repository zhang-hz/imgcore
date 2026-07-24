import type { PipelinePreset } from './pipeline';
import type { ImageId } from './image';

export type BatchId = string;

export type BatchItemState = 'queued' | 'processing' | 'done' | 'failed' | 'cancelled';

export interface BatchItem {
  id: string;
  fileId: ImageId;
  fileName: string;
  state: BatchItemState;
  progress?: number;
  error?: string;
  startedAt?: number;
  completedAt?: number;
  outputPath?: string;
}

export interface BatchJob {
  id: BatchId;
  name: string;
  preset: PipelinePreset;
  items: BatchItem[];
  state: 'idle' | 'running' | 'paused' | 'completed' | 'cancelled';
  createdAt: string; // ISO 8601
  totalItems: number;
  completedItems: number;
  failedItems: number;
  outputDir?: string;
}

export interface BatchProgress {
  batchId: BatchId;
  done: number;
  total: number;
  currentFile?: string;
  success: number;
  failed: number;
}

export interface BatchLogEntry {
  id: string;
  timestamp: number;
  level: 'info' | 'warn' | 'error';
  message: string;
  fileId?: ImageId;
  batchId?: BatchId;
}
