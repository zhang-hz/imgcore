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
  | StateChangedPayload
  | SettingsChangedPayload;
