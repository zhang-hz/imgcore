import { api } from './client';
import type {
  FileEntry, FileMetadata, HistogramData, ThumbnailSize,
} from '../types/image';

export const filesApi = {
  list: () =>
    api.invoke<FileEntry[]>('files.list'),

  select: (fileId: string | null) =>
    api.invoke<void>('files.select', { fileId }),

  add: (paths: string[]) =>
    api.invoke<FileEntry[]>('files.add', { paths }),

  remove: (fileIds: string[]) =>
    api.invoke<void>('files.remove', { fileIds }),

  read: (fileId: string) =>
    api.invoke<unknown>('files.read', { fileId }),

  thumbnails: (fileIds: string[], size: ThumbnailSize) =>
    api.invoke<{ file_id: string; image_url: string }[]>('files.thumbnails', { fileIds, size }),

  metadata: (fileId: string) =>
    api.invoke<FileMetadata>('files.metadata', { fileId }),

  histogram: (fileId: string, bins?: number) =>
    api.invoke<HistogramData>('files.histogram', { fileId, bins }),

  setRating: (fileId: string, rating?: number, colorLabel?: string) =>
    api.invoke<void>('files.set_rating', { fileId, rating, colorLabel }),

  setTags: (fileId: string, tags: string[]) =>
    api.invoke<void>('files.set_tags', { fileId, tags }),

  openDialog: (multiple: boolean) =>
    api.invoke<string[]>('files.open_dialog', { multiple }),
};
