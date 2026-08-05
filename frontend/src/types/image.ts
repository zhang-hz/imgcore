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
  // New v2 API fields
  image_info?: ImageInfo;
  rating?: number;     // 1-5 stars
  tags?: string[];
  has_override?: boolean;
}

export interface ImageInfo {
  width: number;
  height: number;
  format: string;      // "ARW", "DNG", "JPEG"
  bit_depth: number;
  color_space: string; // "sRGB", "AdobeRGB"
}

export interface FileMetadata {
  file_id: string;
  path: string;
  size: number;
  mtime: number;
  /** 后端 Option 字段：无法读取（RAW 等）时为 null */
  image_info: ImageInfo | null;
  exif: ExifSummary;
  rating?: number;
  color_label?: string;
  tags: string[];
  /** 后端 Option 字段：无 GPS 时为 null */
  gps?: GpsCoord | null;
  histogram?: HistogramData;
}

export interface ExifSummary {
  camera_make?: string;
  camera_model?: string;
  lens?: string;
  focal_length?: string;
  aperture?: string;
  shutter_speed?: string;
  iso?: number;
  date_taken?: number;
}

export interface GpsCoord {
  latitude: number;
  longitude: number;
  altitude?: number;
}

export interface HistogramData {
  r: number[];
  g: number[];
  b: number[];
  luminance: number[];
  bins: number;
}

export interface FileGroup {
  id: string;
  name: string;
  fileIds: ImageId[];
  createdAt: number;
  // New v2 API fields
  color?: string;
  file_ids: string[];
  created_at: number;
}

export type ThumbnailSize = 'tiny' | 'small' | 'medium' | 'large';
// tiny=16px, small=64px, medium=256px, large=1024px

export interface ThumbnailEntry {
  file_id: string;
  size: ThumbnailSize;
  image_url: string;
}

export type AppMode = 'library' | 'develop' | 'batch' | 'edit';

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
