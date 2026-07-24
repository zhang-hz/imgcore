export type ImageId = string;

export interface FileEntry {
  id: ImageId;
  path: string;
  name: string;
  size: number;
  mtime: number; // epoch milliseconds
  width?: number;
  height?: number;
  format?: string;
  orientation?: number;
  thumbnailUrl?: string;
}

export interface FileGroup {
  id: string;
  name: string;
  fileIds: ImageId[];
  createdAt: number;
}

export type ThumbnailSize = 'tiny' | 'small' | 'medium' | 'large';

export interface ImageMeta {
  width: number;
  height: number;
  format: string;
  colorSpace: string;
  bitDepth: number;
  orientation: number;
  exposureTime?: number;
  fNumber?: number;
  iso?: number;
  focalLength?: number;
  make?: string;
  model?: string;
  lens?: string;
  dateTime?: string;
  gpsLatitude?: number;
  gpsLongitude?: number;
}

export type SortMode = 'name' | 'date' | 'size' | 'rating' | 'type';
export type SortDirection = 'asc' | 'desc';
