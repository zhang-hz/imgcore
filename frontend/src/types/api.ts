import type { LogEntry } from './pipeline';

// API response wrapper
export interface ApiResult<T> {
  ok: boolean;
  data?: T;
  error?: ApiError;
}

export interface ApiError {
  code: string;
  message: string;
  details?: unknown;
}

// --- files domain ---
export interface FilesAddRequest { paths: string[] }
export interface SetRatingRequest { file_id: string; rating?: number; color_label?: string }
export interface SetTagsRequest { file_id: string; tags: string[] }
export interface FileFilter { name: string; extensions: string[] }

// --- operators domain ---

// --- pipeline domain ---

// --- batch domain ---
export interface BatchStartRequest {
  preset_id: string;
  file_ids: string[];
  params: BatchParams;
}

export interface BatchParams {
  concurrency: number;
  retry_count: number;
  retry_delay_sec: number;
  on_error: 'pause' | 'skip' | 'continue';
  output_dir?: string;
}

export interface BatchFullStatus {
  batch_id: string;
  state: 'idle' | 'running' | 'paused' | 'completed' | 'cancelled' | 'error';
  items: BatchItemStatus[];
  total: number;
  done: number;
  success: number;
  failed: number;
  started_at?: number;
  elapsed_sec?: number;
  eta_sec?: number;
  stages: StageProgress[];
}

export interface BatchItemStatus {
  file_id: string;
  file_name: string;
  status: 'pending' | 'processing' | 'success' | 'error';
  progress: number;
  error?: string;
  duration_ms?: number;
}

export interface StageProgress {
  name: string;
  state: 'pending' | 'running' | 'done' | 'skipped';
  progress: number;
}

// --- preview domain ---
export interface PreviewStatusResponse {
  state: 'idle' | 'rendering' | 'done' | 'error';
  progress?: number;
  image_id?: string;
  error?: string;
}

// --- system domain ---
export interface PingResponse {
  status: string;
  version: string;
  uptime_sec: number;
}

export interface SystemInfo {
  memory: MemoryInfo;
  cache: CacheInfo;
}

export interface MemoryInfo {
  total_mb: number;
  used_mb: number;
  process_mb: number;
}

export interface CacheInfo {
  thumbnail_cache_mb: number;
  thumbnail_cache_count: number;
  preview_cache_mb: number;
}

export interface DiagnosticsInfo {
  recent_logs: LogEntry[];
  cache_hit_ratio: number;
  active_tasks: number;
  dag_nodes: number;
  dag_edges: number;
  loaded_plugins: string[];
}
