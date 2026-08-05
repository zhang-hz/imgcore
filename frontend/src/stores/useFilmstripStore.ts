import { create } from 'zustand';
import { subscribeWithSelector } from 'zustand/middleware';
import { convertFileSrc } from '@tauri-apps/api/core';
import type { ImageId, SortMode, SortDirection, ThumbnailSize, FileGroup, ThumbnailEntry } from '../types/image';
import { filesApi } from '../api/files';
import { groupsApi } from '../api/groups';
import { useAppStore } from './useAppStore';

/** 单文件连续失败自动重试上限（audit F24 重试风暴）：RAW 等永不成功的格式
 *  在连续失败 N 次后停止被 30s 定时器自动重拉（仅手动触发——滚动到可见区
 *  或 removeThumbnailEntry 后可再次请求）。 */
export const MAX_THUMBNAIL_AUTO_RETRIES = 3;

export interface FilmstripState {
  // --- V1 properties (kept for backward compatibility) ---
  thumbnails: Record<ImageId, string>;
  setThumbnail: (id: ImageId, dataUrl: string) => void;
  setThumbnails: (map: Record<ImageId, string>) => void;
  removeThumbnails: (ids: ImageId[]) => void;

  selectedIds: ImageId[];
  setSelectedIds: (ids: ImageId[]) => void;
  toggleSelection: (id: ImageId) => void;
  selectAll: () => void;
  clearSelection: () => void;

  searchQuery: string;
  setSearchQuery: (query: string) => void;

  sortMode: SortMode;
  setSortMode: (mode: SortMode) => void;
  sortDirection: SortDirection;
  setSortDirection: (dir: SortDirection) => void;
  toggleSortDirection: () => void;

  thumbnailSize: ThumbnailSize;
  setThumbnailSize: (size: ThumbnailSize) => void;

  scrollTop: number;
  setScrollTop: (top: number) => void;

  // --- V2 properties (filmstrip state + groups API) ---
  thumbnailEntries: Map<string, ThumbnailEntry>;
  /** 单文件缩略图连续失败计数（audit F24：达到上限后停止定时自动重试）。 */
  thumbnailFailures: Map<string, number>;
  // F03：加入 'type'——SortBar 的 Type 选项此前无对应排序实现（ImageList switch 无 case）
  sortBy: 'name' | 'date' | 'rating' | 'size' | 'type';
  sortOrder: 'asc' | 'desc';
  filterText: string;
  filterType: 'all' | 'image' | 'raw';
  groups: FileGroup[];
  activeGroupId: string | null;

  loadThumbnails: (ids: string[], size: ThumbnailSize) => Promise<void>;
  /** 移除单条缩略图条目（图片加载失败时由组件调用，触发重试拉取）。 */
  removeThumbnailEntry: (id: ImageId) => void;
  setSort: (by: string, order: string) => void;
  setFilter: (text: string) => void;
  setFilterType: (type: 'all' | 'image' | 'raw') => void;
  setActiveGroup: (id: string | null) => void;

  loadGroups: () => Promise<void>;
  createGroup: (name: string) => Promise<void>;
  renameGroup: (id: string, name: string) => Promise<void>;
  removeGroup: (id: string) => Promise<void>;
  addFilesToGroup: (groupId: string, fileIds: string[]) => Promise<void>;
  removeFilesFromGroup: (groupId: string, fileIds: string[]) => Promise<void>;
  setGroupColor: (groupId: string, color: string) => Promise<void>;

  onThumbnailReady: (payload: { file_id: string; size: string; image_url: string }) => void;
}

export const useFilmstripStore = create<FilmstripState>()(
  subscribeWithSelector((set, get) => ({
    // --- V1 state & methods ---
    thumbnails: {},
    setThumbnail: (id, dataUrl) =>
      set((s) => ({ thumbnails: { ...s.thumbnails, [id]: dataUrl } })),
    setThumbnails: (map) => set({ thumbnails: map }),
    removeThumbnails: (ids) =>
      set((s) => {
        const next = { ...s.thumbnails };
        for (const id of ids) delete next[id];
        return { thumbnails: next };
      }),

    selectedIds: [],
    setSelectedIds: (ids) => set({ selectedIds: ids }),
    toggleSelection: (id) =>
      set((s) => ({
        selectedIds: s.selectedIds.includes(id)
          ? s.selectedIds.filter((i) => i !== id)
          : [...s.selectedIds, id],
      })),
    selectAll: () => {
      const { library } = useAppStore.getState();
      set({ selectedIds: library.map((f) => f.id) });
    },
    clearSelection: () => set({ selectedIds: [] }),

    // F02：filterMode/filterGroupId 死状态已删除——分组过滤统一走 V2
    // activeGroupId（ContextBar 与 ImageList 同一数据源）
    searchQuery: '',
    setSearchQuery: (query) => set({ searchQuery: query }),

    sortMode: 'name',
    setSortMode: (mode) => set({
      sortBy: mode as FilmstripState['sortBy'],
      sortMode: mode,
    }),
    sortDirection: 'asc',
    setSortDirection: (dir) => set({
      sortOrder: dir as FilmstripState['sortOrder'],
      sortDirection: dir,
    }),
    toggleSortDirection: () => set((s) => ({
      sortOrder: s.sortOrder === 'asc' ? 'desc' : 'asc',
      sortDirection: s.sortDirection === 'asc' ? 'desc' : 'asc',
    })),

    thumbnailSize: 'medium',
    setThumbnailSize: (size) => set({ thumbnailSize: size }),

    scrollTop: 0,
    setScrollTop: (top) => set({ scrollTop: top }),

    // --- V2 state ---
    thumbnailEntries: new Map(),
    thumbnailFailures: new Map(),
    sortBy: 'name',
    sortOrder: 'asc',
    filterText: '',
    filterType: 'all',
    groups: [],
    activeGroupId: null,

    // --- V2 methods ---
    loadThumbnails: async (ids, size) => {
      try {
        // 后端返回 {file_id, path, error}[]：path 为绝对路径，经 convertFileSrc
        // 转成 asset 协议 URL；失败条目不写入 map（保持"缺失"状态），由
        // ImageList 的定时重试再次请求（audit F24：连续失败计数退避）。
        const items = await filesApi.thumbnails(ids, size);
        const entries = new Map(get().thumbnailEntries);
        const failures = new Map(get().thumbnailFailures);
        // Clean up old blob URLs
        for (const id of ids) {
          const old = entries.get(id);
          if (old?.image_url?.startsWith?.('blob:')) {
            URL.revokeObjectURL(old.image_url);
          }
        }
        ids.forEach((id, i) => {
          const item = items[i];
          if (item?.path) {
            entries.set(id, { file_id: id, size, image_url: convertFileSrc(item.path) });
            // 成功后清零失败计数（audit F24：退避只针对连续失败）
            failures.delete(id);
          } else {
            // 单文件失败：记录 warn 并保持条目缺失；连续失败计数 +1——
            // 达到 MAX_THUMBNAIL_AUTO_RETRIES 后停止定时自动重拉
            //（RAW 等永不成功格式不再形成无限重试风暴）
            console.warn(`[Filmstrip] thumbnail failed for ${id}:`, item?.error ?? 'no data');
            failures.set(id, (failures.get(id) ?? 0) + 1);
          }
        });
        set({ thumbnailEntries: entries, thumbnailFailures: failures });
      } catch (e) {
        console.warn('Failed to load thumbnails:', e);
      }
    },

    removeThumbnailEntry: (id) =>
      set((s) => {
        const entries = new Map(s.thumbnailEntries);
        entries.delete(id);
        // 手动重试（组件 onError 触发）视为新的一轮尝试：清零失败计数
        const failures = new Map(s.thumbnailFailures);
        failures.delete(id);
        return { thumbnailEntries: entries, thumbnailFailures: failures };
      }),

    setSort: (by, order) => set({
      sortBy: by as FilmstripState['sortBy'],
      sortOrder: order as FilmstripState['sortOrder'],
    }),

    setFilter: (text) => set({ filterText: text }),

    setFilterType: (type) => set({ filterType: type }),

    setActiveGroup: (id) => set({ activeGroupId: id }),

    loadGroups: async () => {
      try {
        const groups = await groupsApi.list();
        set({ groups });
      } catch (e) {
        console.warn('Failed to load groups:', e);
      }
    },

    createGroup: async (name) => {
      try {
        const id = await groupsApi.create(name, []);
        set((s) => ({
          groups: [...s.groups, { id, name, fileIds: [], file_ids: [], createdAt: Date.now(), created_at: Date.now() }],
        }));
      } catch (e) {
        console.error('createGroup failed:', e);
        throw e;
      }
    },

    renameGroup: async (id, name) => {
      try {
        await groupsApi.rename(id, name);
        set((s) => ({
          groups: s.groups.map((g) => g.id === id ? { ...g, name } : g),
        }));
      } catch (e) {
        console.error('renameGroup failed:', e);
        throw e;
      }
    },

    removeGroup: async (id) => {
      try {
        await groupsApi.remove(id);
        set((s) => ({
          groups: s.groups.filter((g) => g.id !== id),
        }));
      } catch (e) {
        console.error('removeGroup failed:', e);
        throw e;
      }
    },

    addFilesToGroup: async (groupId, fileIds) => {
      try {
        await groupsApi.addFiles(groupId, fileIds);
        set((s) => ({
          groups: s.groups.map((g) =>
            g.id === groupId
              ? { ...g, fileIds: [...g.fileIds, ...fileIds], file_ids: [...g.file_ids, ...fileIds] }
              : g
          ),
        }));
      } catch (e) {
        console.error('addFilesToGroup failed:', e);
        throw e;
      }
    },

    removeFilesFromGroup: async (groupId, fileIds) => {
      try {
        await groupsApi.removeFiles(groupId, fileIds);
        set((s) => ({
          groups: s.groups.map((g) =>
            g.id === groupId
              ? {
                  ...g,
                  fileIds: g.fileIds.filter((fid) => !fileIds.includes(fid)),
                  file_ids: g.file_ids.filter((fid) => !fileIds.includes(fid)),
                }
              : g
          ),
        }));
      } catch (e) {
        console.error('removeFilesFromGroup failed:', e);
        throw e;
      }
    },

    setGroupColor: async (groupId, color) => {
      try {
        await groupsApi.setColor(groupId, color);
        set((s) => ({
          groups: s.groups.map((g) => g.id === groupId ? { ...g, color } : g),
        }));
      } catch (e) {
        console.error('setGroupColor failed:', e);
        throw e;
      }
    },

    onThumbnailReady: (payload) => {
      set((s) => {
        const entries = new Map(s.thumbnailEntries);
        entries.set(payload.file_id, {
          file_id: payload.file_id,
          size: payload.size as ThumbnailSize,
          image_url: payload.image_url,
        });
        return { thumbnailEntries: entries };
      });
    },
  })),
);
