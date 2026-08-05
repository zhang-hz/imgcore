import { create } from 'zustand';
import { subscribeWithSelector } from 'zustand/middleware';
import type { FileEntry, FileGroup, AppMode } from '../types/image';
import { filesApi } from '../api/files';
import { groupsApi } from '../api/groups';
import { previewApi } from '../api/preview';
import { systemApi } from '../api/system';
// 延迟引用（仅运行时使用，避免与 usePipelineStore 的循环导入在模块求值期互相访问）
import { useBatchStore } from './useBatchStore';
import { usePipelineStore } from './usePipelineStore';

export interface AppState {
  // --- V1 properties (kept for backward compatibility) ---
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

  // --- V2 properties (API-backed) ---
  files: FileEntry[];
  selectedFileIds: Set<string>;
  selectedFileId: string | null;

  backendStatus: 'connected' | 'connecting' | 'disconnected';
  systemInfo: {
    memory: { total_mb: number; used_mb: number; process_mb: number };
    cache: { thumbnail_cache_mb: number; thumbnail_cache_count: number; preview_cache_mb: number };
  } | null;

  loadFiles: () => Promise<void>;
  addFilePaths: (paths: string[]) => Promise<void>;
  removeFilesById: (ids: string[]) => Promise<void>;
  selectFile: (id: string, multi?: boolean) => void;
  selectRange: (fromId: string, toId: string) => void;
  clearSelection: () => void;
  sendToBatch: () => void;
  pingBackend: () => Promise<void>;
  loadSystemInfo: () => Promise<void>;
  onStateChanged: () => void;
}

export const useAppStore = create<AppState>()(
  subscribeWithSelector((set, get) => ({
    // --- V1 state & methods ---
    mode: 'develop',
    setMode: (mode) => set({ mode }),
    toggleMode: () => set((s) => ({ mode: s.mode === 'edit' ? 'batch' : 'edit' })),

    activeFileId: null,
    setActiveFileId: (id) => set({ activeFileId: id }),

    library: [],
    groups: [],
    setLibrary: (files) => set({ library: files, files }),
    addFiles: (files) =>
      set((s) => {
        const existing = new Set(s.files.map(f => f.id));
        const unique = files.filter(f => !existing.has(f.id));
        return {
          library: [...s.library, ...unique],
          files: [...s.files, ...unique],
        };
      }),
    removeFiles: (ids) =>
      set((s) => {
        // F02：与 removeFilesById 同样清理 selectedFileIds Set（旧实现只清
        // activeFileId/selectedFileId，残留幽灵选中——MultiSelectBar 计数
        // 与实际高亮不一致）
        const fileIds = new Set(s.selectedFileIds);
        ids.forEach((id) => fileIds.delete(id));
        return {
          library: s.library.filter((f) => !ids.includes(f.id)),
          files: s.files.filter((f) => !ids.includes(f.id)),
          activeFileId: s.activeFileId && ids.includes(s.activeFileId) ? null : s.activeFileId,
          selectedFileId: s.selectedFileId && ids.includes(s.selectedFileId) ? null : s.selectedFileId,
          selectedFileIds: fileIds,
        };
      }),
    setGroups: (groups) => set({ groups }),

    isDirty: false,
    setIsDirty: (dirty) => set({ isDirty: dirty }),

    lastSaveTimestamp: Date.now(),
    setLastSaveTimestamp: (ts) => set({ lastSaveTimestamp: ts }),

    // --- V2 state & methods ---
    files: [],
    selectedFileIds: new Set(),
    selectedFileId: null,

    backendStatus: 'disconnected',
    systemInfo: null,

    loadFiles: async () => {
      try {
        const files = await filesApi.list();
        set({ files, library: files });
        // Also refresh groups
        try {
          const groups = await groupsApi.list();
          set({ groups });
        } catch {
          // groups non-critical, fail silently
        }
      } catch (e) {
        console.warn('Failed to load files:', e);
      }
    },

    addFilePaths: async (paths) => {
      try {
        const newFiles = await filesApi.add(paths);
        if (newFiles.length > 0) {
          set((s) => ({ files: [...s.files, ...newFiles], library: [...s.library, ...newFiles] }));
        }
      } catch (e) {
        console.warn('Failed to add files:', e);
        throw e;
      }
    },

    removeFilesById: async (ids) => {
      try {
        await filesApi.remove(ids);
        set((s) => {
          const remaining = s.files.filter((f) => !ids.includes(f.id));
          const fileId = s.selectedFileId && ids.includes(s.selectedFileId) ? null : s.selectedFileId;
          const fileIds = new Set(s.selectedFileIds);
          ids.forEach((id) => fileIds.delete(id));
          return {
            files: remaining,
            library: remaining,
            selectedFileId: fileId,
            selectedFileIds: fileIds,
            activeFileId: s.activeFileId && ids.includes(s.activeFileId) ? null : s.activeFileId,
          };
        });
      } catch (e) {
        console.warn('Failed to remove files:', e);
      }
    },

    selectFile: (id, multi = false) => {
      const prevActive = get().activeFileId;
      set((s) => {
        if (multi) {
          const next = new Set(s.selectedFileIds);
          const wasPresent = next.has(id);
          if (wasPresent) {
            next.delete(id);
          } else {
            next.add(id);
          }
          return {
            selectedFileIds: next,
            selectedFileId: wasPresent ? (next.values().next().value ?? null) : id,
            // 取消选择时活动文件跟随剩余选中集（无选中则 null），
            // 避免活动文件指向已被取消选择的文件
            activeFileId: wasPresent ? (next.values().next().value ?? null) : id,
            mode: 'develop',
          };
        }
        return {
          selectedFileId: id,
          selectedFileIds: new Set([id]),
          activeFileId: id,
          mode: 'develop',
        };
      });
      // 后端记录活动文件（pipeline_execute 的 no_active_file 错误路径来源）；
      // fire-and-forget：失败由 ApiClient toast 提示，不影响本地选择状态
      void filesApi.select(id).catch(() => {});
      // F02：切换文件时清空旧文件渲染缓存并为新文件重取预览——
      // 否则预览区显示上一个文件的渲染图（previewImageUrl 不按文件区分）
      if (id !== prevActive) {
        const pipeline = usePipelineStore.getState();
        pipeline.clearPreview();
        const pipelineId = pipeline.pipelineId;
        if (pipelineId) {
          void (async () => {
            try {
              await previewApi.request(id, pipelineId);
            } catch {
              // 失败由 ApiClient toast 提示，不影响本地选择状态
            }
          })();
        }
      }
    },

    selectRange: (fromId, toId) => {
      set((s) => {
        const ids = s.files.map((f) => f.id);
        const fromIdx = ids.indexOf(fromId);
        const toIdx = ids.indexOf(toId);
        if (fromIdx === -1 || toIdx === -1) return s;
        const start = Math.min(fromIdx, toIdx);
        const end = Math.max(fromIdx, toIdx);
        const range = new Set(ids.slice(start, end + 1));
        // F02：与 selectFile 同步写 activeFileId（旧实现遗漏——预览/覆盖
        // 目标与选中集不一致）
        return { selectedFileIds: range, selectedFileId: toId, activeFileId: toId, mode: 'develop' };
      });
    },

    clearSelection: () => set({ selectedFileIds: new Set(), selectedFileId: null }),

    sendToBatch: () => {
      const { selectedFileIds } = get();
      if (selectedFileIds.size > 0) {
        const fileIds = Array.from(selectedFileIds);
        // 修复（E2E task-11-part2 实测）：事件在 BatchView 挂载前派发即丢失
        // （BatchQueue 的 imgcore:send-to-batch 监听器此时尚未注册 → 批处理永不启动）。
        // 改为直接调用 batch store 启动（真实批处理入口），事件保留仅供兼容。
        useBatchStore.getState().startBatchV2(
          usePipelineStore.getState().pipelineId ?? '',
          fileIds,
        ).catch(() => { /* 失败由 ApiClient toast 提示 */ });
        window.dispatchEvent(new CustomEvent('imgcore:send-to-batch', {
          detail: { fileIds },
        }));
        set({ mode: 'batch' });
      }
    },

    pingBackend: async () => {
      try {
        await systemApi.ping();
        set({ backendStatus: 'connected' });
      } catch {
        set({ backendStatus: 'disconnected' });
      }
    },

    loadSystemInfo: async () => {
      try {
        const info = await systemApi.info();
        set({ systemInfo: info });
      } catch {
        // Silently fail — info is non-critical
      }
    },

    onStateChanged: () => {
      get().loadFiles();
    },
  })),
);
