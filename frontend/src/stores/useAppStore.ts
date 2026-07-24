import { create } from 'zustand';
import { subscribeWithSelector } from 'zustand/middleware';
import type { FileEntry, FileGroup } from '../types/image';

export type AppMode = 'edit' | 'batch';

export interface AppState {
  mode: AppMode;
  setMode: (mode: AppMode) => void;
  toggleMode: () => void;

  activeFileId: string | null;
  setActiveFileId: (id: string | null) => void;

  library: FileEntry[];
  groups: FileGroup[];
  setLibrary: (files: FileEntry[]) => void;
  addFiles: (files: FileEntry[]) => void;
  removeFiles: (ids: string[]) => void;
  setGroups: (groups: FileGroup[]) => void;

  isDirty: boolean;
  setIsDirty: (dirty: boolean) => void;

  lastSaveTimestamp: number;
  setLastSaveTimestamp: (ts: number) => void;
}

export const useAppStore = create<AppState>()(
  subscribeWithSelector((set) => ({
    mode: 'edit',
    setMode: (mode) => set({ mode }),
    toggleMode: () => set((s) => ({ mode: s.mode === 'edit' ? 'batch' : 'edit' })),

    activeFileId: null,
    setActiveFileId: (id) => set({ activeFileId: id }),

    library: [],
    groups: [],
    setLibrary: (files) => set({ library: files }),
    addFiles: (files) => set((s) => ({ library: [...s.library, ...files] })),
    removeFiles: (ids) =>
      set((s) => ({
        library: s.library.filter((f) => !ids.includes(f.id)),
        activeFileId: s.activeFileId && ids.includes(s.activeFileId) ? null : s.activeFileId,
      })),
    setGroups: (groups) => set({ groups }),

    isDirty: false,
    setIsDirty: (dirty) => set({ isDirty: dirty }),

    lastSaveTimestamp: Date.now(),
    setLastSaveTimestamp: (ts) => set({ lastSaveTimestamp: ts }),
  })),
);
