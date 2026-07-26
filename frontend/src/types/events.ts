import type { BatchProgress } from './batch';
import type { ImageId, ThumbnailSize } from './image';

export type AppEventKind =
  | 'batch_progress'
  | 'preview_updated'
  | 'thumbnail_ready'
  | 'log_error'
  | 'state_changed'
  | 'settings_changed';

export interface AppEventBase {
  kind: AppEventKind;
}

export interface BatchProgressEvent extends AppEventBase {
  kind: 'batch_progress';
  progress: BatchProgress;
}

export interface PreviewUpdatedEvent extends AppEventBase {
  kind: 'preview_updated';
  nodeId: string;
  imageId: string;
  status: string;
}

export interface ThumbnailReadyEvent extends AppEventBase {
  kind: 'thumbnail_ready';
  fileId: ImageId;
  size: ThumbnailSize;
  imageId: string;
}

export interface LogErrorEvent extends AppEventBase {
  kind: 'log_error';
  fileId?: ImageId;
  error: string;
}

export interface StateChangedEvent extends AppEventBase {
  kind: 'state_changed';
  kindName: string;
}

export interface SettingsChangedEvent extends AppEventBase {
  kind: 'settings_changed';
}

export type AppEvent =
  | BatchProgressEvent
  | PreviewUpdatedEvent
  | ThumbnailReadyEvent
  | LogErrorEvent
  | StateChangedEvent
  | SettingsChangedEvent;

// --- V2 API payload types ---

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
