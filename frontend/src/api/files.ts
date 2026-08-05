import { api } from './client';
import type {
  FileEntry, FileMetadata, HistogramData, ThumbnailSize,
} from '../types/image';

/** files_thumbnails 单条结果（与后端 ThumbnailResponse 契约对齐）。 */
export interface ThumbnailItem {
  file_id: string;
  /** 缩略图绝对路径（可直接 convertFileSrc）；失败时为 null */
  path: string | null;
  /** 失败原因（成功时为 null） */
  error?: string | null;
}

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

  // 后端返回 {file_id, path, error}[]：path 是可直接 convertFileSrc 的
  // 缩略图绝对路径；单文件失败时 path 为 null、error 携带原因（逐文件隔离，
  // 不整批报错）。
  thumbnails: (fileIds: string[], size: ThumbnailSize) =>
    api.invoke<ThumbnailItem[]>('files_thumbnails', { fileIds, size }),

  metadata: (fileId: string) =>
    api.invoke<FileMetadata>('files_metadata', { fileId }),

  histogram: (fileId: string, bins?: number) =>
    api.invoke<HistogramData>('files_histogram', { fileId, bins }),

  setRating: (fileId: string, rating?: number, colorLabel?: string | null) =>
    api.invoke<void>('files_set_rating', { fileId, rating, colorLabel }),

  setTags: (fileId: string, tags: string[]) =>
    api.invoke<void>('files_set_tags', { fileId, tags }),

  // 打开系统文件对话框并把所选文件加入图库（后端已持久化）。
  // 返回值是新增条目的 id 列表（Uuid 字符串），不是路径——
  // 调用方不得把返回值当路径再调 filesApi.add（否则产生幻影条目）。
  openDialog: (multiple: boolean) =>
    api.invoke<string[]>('files_open_dialog', { multiple }),
};
