// --- API payload types ---

// 后端日志条目（serde snake_case；T4b batch_progress.logs 增量与 log_entry 共用）
export interface BackendLogEntry {
  ts: number;
  level: 'info' | 'success' | 'warn' | 'error';
  code: string;
  message: string;
  batch_id?: string;
  file_id?: string;
  execution_id?: string;
  node_id?: string;
  duration_ms?: number;
}

export interface BatchProgressPayload {
  kind: 'batch_progress';
  // 真实状态（F10：含 completed/cancelled 终态；修复前后端硬编码 running）
  state: 'running' | 'paused' | 'completed' | 'cancelled';
  batch_id: string;
  done: number;
  total: number;
  success: number;
  failed: number;
  current_file: string | null;
  stages: { name: string; state: string; progress: number }[];
  elapsed_sec: number;
  eta_sec: number | null;
  // 逐文件完成状态快照（file_id → done/failed；运行中逐步填充，终态完整）
  item_statuses?: { file_id: string; status: 'done' | 'failed' }[];
  // T4b（spec §16）：进度事件间新落环的后端日志增量（空时后端省略字段）
  logs?: BackendLogEntry[];
}

export interface PreviewUpdatedPayload {
  kind: 'preview_updated';
  node_id: string;
  image_id: string;
  status: 'recomputing' | 'ok' | 'error';
  image_url?: string;
  // F5（spec §16）：自上次 preview_updated 以来新落环的后端日志增量，
  // 与 batch_progress.logs 同契约（snake_case 字段，需映射 camelCase）
  logs?: BackendLogEntry[];
}

export interface ThumbnailReadyPayload {
  kind: 'thumbnail_ready';
  file_id: string;
  size: 'tiny' | 'small' | 'medium' | 'large';
  image_url: string;
}

export interface LogErrorPayload {
  kind: 'log_error';
  file_id?: string;
  error: string;
  severity: 'warning' | 'error' | 'fatal';
  timestamp: number;
}

// T3a/T3b 后端日志桥：`app_event`（`{ kind: "log_entry", entry }`）推送。
// entry 字段名与后端 serde 序列化一致（snake_case）。
export interface LogEntryPayload {
  kind: 'log_entry';
  entry: BackendLogEntry;
}

export interface StateChangedPayload {
  kind: 'state_changed';
  state_kind: 'batch' | 'library' | 'pipeline';
}

export type SettingsChangedPayload = {
  kind: 'settings_changed';
};

export type AppEventPayload =
  | BatchProgressPayload
  | PreviewUpdatedPayload
  | ThumbnailReadyPayload
  | LogErrorPayload
  | LogEntryPayload
  | StateChangedPayload
  | SettingsChangedPayload;
