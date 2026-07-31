// --- API payload types ---

export interface BatchProgressPayload {
  kind: 'batch_progress';
  batch_id: string;
  state: 'running' | 'paused' | 'completed' | 'cancelled';
  done: number;
  total: number;
  success: number;
  failed: number;
  current_file: string | null;
  stages: { name: string; state: string; progress: number }[];
  elapsed_sec: number;
  eta_sec: number | null;
}

export interface PreviewUpdatedPayload {
  kind: 'preview_updated';
  node_id: string;
  image_id: string;
  status: 'recomputing' | 'ok' | 'error';
  image_url?: string;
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
  entry: {
    ts: number;
    level: 'info' | 'success' | 'warn' | 'error';
    code: string;
    message: string;
    batch_id?: string;
    file_id?: string;
    execution_id?: string;
    node_id?: string;
    duration_ms?: number;
  };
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
