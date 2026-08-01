import { api } from './client';
import type {
  FileEntry, FileMetadata, HistogramData, ThumbnailSize,
} from '../types/image';

export const filesApi = {
  list: () =>
    api.invoke<FileEntry[]>('files_list'),

  select: (fileId: string | null) =>
    api.invoke<void>('files_select', { fileId }),

  add: (paths: string[]) =>
    api.invoke<FileEntry[]>('files_add', { paths }),

  remove: (fileIds: string[]) =>
    api.invoke<void>('files_remove', { fileIds }),

  read: (fileId: string) =>
    api.invoke<unknown>('files_read', { fileId }),

  thumbnails: (fileIds: string[], size: ThumbnailSize) =>
    api.invoke<{ file_id: string; image_url: string }[]>('files_thumbnails', { fileIds, size }),

  metadata: (fileId: string) =>
    api.invoke<FileMetadata>('files_metadata', { fileId }),

  histogram: (fileId: string, bins?: number) =>
    api.invoke<HistogramData>('files_histogram', { fileId, bins }),

  setRating: (fileId: string, rating?: number, colorLabel?: string) =>
    api.invoke<void>('files_set_rating', { fileId, rating, colorLabel }),

  setTags: (fileId: string, tags: string[]) =>
    api.invoke<void>('files_set_tags', { fileId, tags }),

  openDialog: (multiple: boolean) =>
    api.invoke<string[]>('files_open_dialog', { multiple }),
};
