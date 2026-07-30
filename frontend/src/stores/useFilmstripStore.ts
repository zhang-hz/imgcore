import { create } from 'zustand';
import { subscribeWithSelector } from 'zustand/middleware';
import type { ImageId, SortMode, SortDirection, ThumbnailSize, FileGroup, ThumbnailEntry } from '../types/image';
import { filesApi } from '../api/files';
import { groupsApi } from '../api/groups';
import { useAppStore } from './useAppStore';

export type FilterMode = 'all' | 'starred' | 'group' | 'recent' | 'format';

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

  filterMode: FilterMode;
  setFilterMode: (mode: FilterMode) => void;
  filterGroupId: string | null;
  setFilterGroupId: (id: string | null) => void;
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
  sortBy: 'name' | 'date' | 'rating' | 'size';
  sortOrder: 'asc' | 'desc';
  filterText: string;
  filterType: 'all' | 'image' | 'raw';
  groups: FileGroup[];
  activeGroupId: string | null;

  loadThumbnails: (ids: string[], size: ThumbnailSize) => Promise<void>;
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

    filterMode: 'all',
    setFilterMode: (mode) => set({ filterMode: mode }),
    filterGroupId: null,
    setFilterGroupId: (id) => set({ filterGroupId: id }),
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
    sortBy: 'name',
    sortOrder: 'asc',
    filterText: '',
    filterType: 'all',
    groups: [],
    activeGroupId: null,

    // --- V2 methods ---
    loadThumbnails: async (ids, size) => {
      try {
        // Phase 1: thumbnails returns JSON {file_id, image_url}[]
        const images = await filesApi.thumbnails(ids, size);
        const entries = new Map(get().thumbnailEntries);
        // Clean up old blob URLs
        for (const id of ids) {
          const old = entries.get(id);
          if (old?.image_url?.startsWith?.('blob:')) {
            URL.revokeObjectURL(old.image_url);
          }
        }
        ids.forEach((id, i) => {
          entries.set(id, { file_id: id, size, image_url: images[i]?.image_url ?? '' });
        });
        set({ thumbnailEntries: entries });
      } catch (e) {
        console.warn('Failed to load thumbnails:', e);
      }
    },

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
