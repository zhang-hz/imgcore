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
