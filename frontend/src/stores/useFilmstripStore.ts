import { create } from 'zustand';
import { subscribeWithSelector } from 'zustand/middleware';
import type { ImageId, SortMode, SortDirection, ThumbnailSize } from '../types/image';

export type FilterMode = 'all' | 'starred' | 'group' | 'recent' | 'format';

export interface FilmstripState {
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
}

export const useFilmstripStore = create<FilmstripState>()(
  subscribeWithSelector((set) => ({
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
      // Implementation receives files from outside
    },
    clearSelection: () => set({ selectedIds: [] }),

    filterMode: 'all',
    setFilterMode: (mode) => set({ filterMode: mode }),
    filterGroupId: null,
    setFilterGroupId: (id) => set({ filterGroupId: id }),
    searchQuery: '',
    setSearchQuery: (query) => set({ searchQuery: query }),

    sortMode: 'name',
    setSortMode: (mode) => set({ sortMode: mode }),
    sortDirection: 'asc',
    setSortDirection: (dir) => set({ sortDirection: dir }),
    toggleSortDirection: () =>
      set((s) => ({ sortDirection: s.sortDirection === 'asc' ? 'desc' : 'asc' })),

    thumbnailSize: 'medium',
    setThumbnailSize: (size) => set({ thumbnailSize: size }),

    scrollTop: 0,
    setScrollTop: (top) => set({ scrollTop: top }),
  })),
);
