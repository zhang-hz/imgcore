import { describe, it, expect, beforeEach, vi } from 'vitest';
import { render, fireEvent } from '@testing-library/react';
import { GroupChips } from '../components/filmstrip/GroupChips';
import { useAppStore } from '../stores/useAppStore';
import { useFilmstripStore } from '../stores/useFilmstripStore';
import { usePipelineStore } from '../stores/usePipelineStore';
import { useSettingsStore } from '../stores/useSettingsStore';
import { useOverrideStore } from '../stores/useOverrideStore';
import { useBatchStore } from '../stores/useBatchStore';
import { useLogStore } from '../stores/useLogStore';
import { usePluginStore } from '../stores/usePluginStore';
import { useToastStore } from '../stores/useToastStore';
import type { PipelineStatus } from '../types/pipeline';

const mockOperatorsApi = vi.hoisted(() => ({
  list: vi.fn(),
  categories: vi.fn(),
  schema: vi.fn(),
}));

const mockPipelineApi = vi.hoisted(() => ({
  getGraph: vi.fn(),
  setGraph: vi.fn(),
  save: vi.fn(),
  load: vi.fn(),
  addNode: vi.fn(),
  removeNode: vi.fn(),
  connectNodes: vi.fn(),
  disconnectNodes: vi.fn(),
  renameNode: vi.fn(),
  copyNode: vi.fn(),
  duplicateNode: vi.fn(),
  toggleNode: vi.fn(),
  setParams: vi.fn(),
  getParams: vi.fn(),
  execute: vi.fn(),
  validate: vi.fn(),
  status: vi.fn(),
  logs: vi.fn(),
}));

const mockPreviewApi = vi.hoisted(() => ({
  request: vi.fn(),
  status: vi.fn(),
  cancel: vi.fn(),
}));

const mockSettingsApi = vi.hoisted(() => ({
  get: vi.fn(),
  set: vi.fn(),
}));

vi.mock('../api/operators', () => ({
  operatorsApi: mockOperatorsApi,
}));

vi.mock('../api/pipeline', () => ({
  pipelineApi: mockPipelineApi,
}));

vi.mock('../api/preview', () => ({
  previewApi: mockPreviewApi,
}));

// 保留真实 toFrontend/toBackend 映射，仅替换 settingsApi（后端调用）
vi.mock('../api/settings', async (importOriginal) => {
  const mod = await importOriginal<typeof import('../api/settings')>();
  return { ...mod, settingsApi: mockSettingsApi };
});

// P1-A：files_thumbnails 契约（{file_id, path, error}[]）+ convertFileSrc 包装
const mockFilesApi = vi.hoisted(() => ({
  thumbnails: vi.fn(),
  // 其余方法默认返回 resolved Promise（现有测试会调用 filesApi.select(...).catch）
  list: vi.fn(() => Promise.resolve([])),
  add: vi.fn(() => Promise.resolve([])),
  remove: vi.fn(() => Promise.resolve()),
  select: vi.fn(() => Promise.resolve()),
  read: vi.fn(() => Promise.resolve()),
  metadata: vi.fn(() => Promise.resolve()),
  histogram: vi.fn(() => Promise.resolve()),
  setRating: vi.fn(() => Promise.resolve()),
  setTags: vi.fn(() => Promise.resolve()),
  openDialog: vi.fn(() => Promise.resolve([])),
}));

const mockCore = vi.hoisted(() => ({
  convertFileSrc: vi.fn((p: string) => `asset://${p}`),
  invoke: vi.fn(),
}));

vi.mock('../api/files', () => ({
  filesApi: mockFilesApi,
}));

// GroupChips 真实组件测试（审计 F28）需要 groupsApi（store 的 createGroup 等
// 动作会调用它；其余测试不触碰该模块，mock 无副作用）
const mockGroupsApi = vi.hoisted(() => ({
  list: vi.fn(() => Promise.resolve([])),
  create: vi.fn(() => Promise.resolve('new-group-1')),
  remove: vi.fn(() => Promise.resolve()),
  rename: vi.fn(() => Promise.resolve()),
  addFiles: vi.fn(() => Promise.resolve()),
  removeFiles: vi.fn(() => Promise.resolve()),
  setColor: vi.fn(() => Promise.resolve()),
}));

vi.mock('../api/groups', () => ({
  groupsApi: mockGroupsApi,
}));

vi.mock('@tauri-apps/api/core', () => mockCore);


describe('sort state delegation', () => {
  beforeEach(() => {
    useFilmstripStore.setState(useFilmstripStore.getInitialState());
  });

  it('should delegate V1 setSortMode to V2 sortBy', () => {
    useFilmstripStore.getState().setSortMode('date');
    expect(useFilmstripStore.getState().sortBy).toBe('date');
  });

  it('should delegate V1 setSortDirection to V2 sortOrder', () => {
    useFilmstripStore.getState().setSortDirection('desc');
    expect(useFilmstripStore.getState().sortOrder).toBe('desc');
  });

  it('should toggle sort direction', () => {
    const store = useFilmstripStore.getState();
    expect(store.sortOrder).toBe('asc');
    store.toggleSortDirection();
    expect(useFilmstripStore.getState().sortOrder).toBe('desc');
    store.toggleSortDirection();
    expect(useFilmstripStore.getState().sortOrder).toBe('asc');
  });

  it('should read V2 sortBy via setSort', () => {
    useFilmstripStore.getState().setSort('date', 'desc');
    expect(useFilmstripStore.getState().sortBy).toBe('date');
    expect(useFilmstripStore.getState().sortOrder).toBe('desc');
  });
});



describe('useAppStore', () => {
  beforeEach(() => {
    useAppStore.setState(useAppStore.getInitialState());
  });

  it('should toggle mode', () => {
    expect(useAppStore.getState().mode).toBe('develop');
    useAppStore.getState().toggleMode();
    expect(useAppStore.getState().mode).toBe('edit');
    useAppStore.getState().toggleMode();
    expect(useAppStore.getState().mode).toBe('batch');
  });

  it('should add and remove files', () => {
    useAppStore.getState().addFiles([{ id: '1', path: '/a.jpg', name: 'a.jpg', size: 0, mtime: 0 }]);
    expect(useAppStore.getState().library.length).toBe(1);
    useAppStore.getState().removeFiles(['1']);
    expect(useAppStore.getState().library.length).toBe(0);
  });

  it('should set and clear active file', () => {
    useAppStore.getState().setActiveFileId('file1');
    expect(useAppStore.getState().activeFileId).toBe('file1');
    useAppStore.getState().setActiveFileId(null);
    expect(useAppStore.getState().activeFileId).toBeNull();
  });

  it('should set dirty flag', () => {
    expect(useAppStore.getState().isDirty).toBe(false);
    useAppStore.getState().setIsDirty(true);
    expect(useAppStore.getState().isDirty).toBe(true);
  });

  it('should switch to develop mode on file select', () => {
    const { selectFile, setMode } = useAppStore.getState();
    // 先切到 library 模式
    setMode('library');
    expect(useAppStore.getState().mode).toBe('library');

    // select a file → mode 自动切到 develop
    selectFile('test-file-1');
    expect(useAppStore.getState().mode).toBe('develop');
    expect(useAppStore.getState().selectedFileId).toBe('test-file-1');
  });

  it('removeFiles 同步清理 selectedFileIds，无幽灵选中（审计 F02）', () => {
    useAppStore.getState().addFiles([
      { id: '1', path: '/a.jpg', name: 'a.jpg', size: 0, mtime: 0 },
      { id: '2', path: '/b.jpg', name: 'b.jpg', size: 0, mtime: 0 },
    ]);
    useAppStore.getState().selectFile('1');
    useAppStore.getState().selectFile('2', true);
    expect(useAppStore.getState().selectedFileIds.has('1')).toBe(true);
    expect(useAppStore.getState().selectedFileIds.has('2')).toBe(true);

    useAppStore.getState().removeFiles(['1']);
    const selectedFileIds = useAppStore.getState().selectedFileIds;
    expect(selectedFileIds.has('1')).toBe(false);
    expect(selectedFileIds.has('2')).toBe(true);
    // 移除的文件也从 selectedFileId/activeFileId 清除
    expect(useAppStore.getState().selectedFileId).toBe('2');
    expect(useAppStore.getState().activeFileId).toBe('2');
  });

  it('selectRange 同步写 activeFileId（审计 F02）', () => {
    useAppStore.getState().addFiles([
      { id: '1', path: '/a.jpg', name: 'a.jpg', size: 0, mtime: 0 },
      { id: '2', path: '/b.jpg', name: 'b.jpg', size: 0, mtime: 0 },
      { id: '3', path: '/c.jpg', name: 'c.jpg', size: 0, mtime: 0 },
    ]);
    useAppStore.getState().selectRange('1', '3');
    expect(useAppStore.getState().selectedFileIds.size).toBe(3);
    expect(useAppStore.getState().selectedFileId).toBe('3');
    // 预览/覆盖目标与选中集一致（旧实现遗漏 activeFileId）
    expect(useAppStore.getState().activeFileId).toBe('3');
  });

});

describe('useFilmstripStore', () => {
  beforeEach(() => {
    // F02：filterMode/filterGroupId 死状态已删除（分组过滤统一 activeGroupId）
    useFilmstripStore.setState({
      thumbnails: {},
      selectedIds: [],
      searchQuery: '',
      sortMode: 'name',
      sortDirection: 'asc',
      thumbnailSize: 'medium',
      scrollTop: 0,
    });
  });

  it('should toggle selection', () => {
    useFilmstripStore.getState().toggleSelection('img1');
    expect(useFilmstripStore.getState().selectedIds).toContain('img1');
    useFilmstripStore.getState().toggleSelection('img1');
    expect(useFilmstripStore.getState().selectedIds).not.toContain('img1');
  });

  it('should set thumbnail', () => {
    useFilmstripStore.getState().setThumbnail('img1', 'data:image/png;base64,abc');
    expect(useFilmstripStore.getState().thumbnails['img1']).toBe('data:image/png;base64,abc');
  });

  it('should clear selection', () => {
    useFilmstripStore.getState().toggleSelection('img1');
    useFilmstripStore.getState().clearSelection();
    expect(useFilmstripStore.getState().selectedIds).toEqual([]);
  });

  it('should toggle sort direction', () => {
    expect(useFilmstripStore.getState().sortDirection).toBe('asc');
    useFilmstripStore.getState().toggleSortDirection();
    expect(useFilmstripStore.getState().sortDirection).toBe('desc');
    useFilmstripStore.getState().toggleSortDirection();
    expect(useFilmstripStore.getState().sortDirection).toBe('asc');
  });
});

describe('useFilmstripStore loadThumbnails (P1-A 契约)', () => {
  beforeEach(() => {
    useFilmstripStore.setState(useFilmstripStore.getInitialState());
    vi.clearAllMocks();
  });

  it('路径经 convertFileSrc 包装写入条目；失败条目不写入（可重试）', async () => {
    // 后端按请求顺序逐条回显（f1 成功 / f2 失败）
    mockFilesApi.thumbnails.mockImplementation(async (ids: string[]) =>
      ids.map((id) =>
        id === 'f1'
          ? { file_id: id, path: '/tmp/thumb_f1_small.jpg', error: null }
          : { file_id: id, path: null, error: 'decode error: unsupported format' },
      ),
    );

    await useFilmstripStore.getState().loadThumbnails(['f1', 'f2'], 'small');

    expect(mockFilesApi.thumbnails).toHaveBeenCalledWith(['f1', 'f2'], 'small');
    const entries = useFilmstripStore.getState().thumbnailEntries;
    // 成功条目：convertFileSrc(path) 结果（非空 URL）
    const e1 = entries.get('f1');
    expect(e1?.image_url).toBe('asset:///tmp/thumb_f1_small.jpg');
    expect(e1?.image_url.length).toBeGreaterThan(0);
    // 失败条目保持缺失——ImageList 定时重试会再次请求
    expect(entries.get('f2')).toBeUndefined();
    // 失败有 warn 日志（前端可据此观测并重试）
    const warnSpy = vi.spyOn(console, 'warn').mockImplementation(() => {});
    await useFilmstripStore.getState().loadThumbnails(['f2'], 'small');
    expect(warnSpy).toHaveBeenCalled();
    expect(warnSpy.mock.calls[0][0]).toContain('thumbnail failed for f2');
    warnSpy.mockRestore();
  });

  it('请求整体失败：记录 warn，不写入任何条目', async () => {
    mockFilesApi.thumbnails.mockRejectedValue(new Error('IPC failed'));
    const warnSpy = vi.spyOn(console, 'warn').mockImplementation(() => {});

    await useFilmstripStore.getState().loadThumbnails(['f1'], 'small');

    expect(useFilmstripStore.getState().thumbnailEntries.size).toBe(0);
    expect(warnSpy).toHaveBeenCalled();
    warnSpy.mockRestore();
  });

  it('removeThumbnailEntry 删除单条（组件 img onError 触发重试用）', () => {
    useFilmstripStore.setState((s) => {
      const entries = new Map(s.thumbnailEntries);
      entries.set('f1', { file_id: 'f1', size: 'small', image_url: 'asset://x' });
      return { thumbnailEntries: entries };
    });
    useFilmstripStore.getState().removeThumbnailEntry('f1');
    expect(useFilmstripStore.getState().thumbnailEntries.has('f1')).toBe(false);
  });

  it('失败计数：连续失败 +1、成功清零、removeThumbnailEntry 重置（audit F24 退避）', async () => {
    // 连续失败：f2 每次请求都失败
    mockFilesApi.thumbnails.mockImplementation(async (ids: string[]) =>
      ids.map((id) =>
        id === 'f1'
          ? { file_id: id, path: '/tmp/thumb_f1.jpg', error: null }
          : { file_id: id, path: null, error: 'decode error: unsupported format' },
      ),
    );

    await useFilmstripStore.getState().loadThumbnails(['f1', 'f2'], 'small');
    expect(useFilmstripStore.getState().thumbnailFailures.get('f2')).toBe(1);
    // 成功条目不产生失败计数
    expect(useFilmstripStore.getState().thumbnailFailures.has('f1')).toBe(false);

    await useFilmstripStore.getState().loadThumbnails(['f1', 'f2'], 'small');
    expect(useFilmstripStore.getState().thumbnailFailures.get('f2')).toBe(2);

    // f1 失败一次后成功 → 计数清零
    await useFilmstripStore.getState().loadThumbnails(['f1'], 'small');
    expect(useFilmstripStore.getState().thumbnailFailures.has('f1')).toBe(false);

    // removeThumbnailEntry（手动重试入口）重置失败计数
    await useFilmstripStore.getState().loadThumbnails(['f2'], 'small');
    expect(useFilmstripStore.getState().thumbnailFailures.get('f2')).toBe(3);
    useFilmstripStore.getState().removeThumbnailEntry('f2');
    expect(useFilmstripStore.getState().thumbnailFailures.has('f2')).toBe(false);
  });
});

describe('usePipelineStore', () => {
  beforeEach(() => {
    usePipelineStore.setState({ nodes: [], edges: [], selectedNodeId: null, undoStack: [], redoStack: [] });
    vi.clearAllMocks();
  });

  it('should add and remove nodes', () => {
    const id = usePipelineStore.getState().addNode({
      id: '', opId: 'exposure', x: 100, y: 100, params: { exposure: 1.0 }, enabled: true,
    });
    expect(usePipelineStore.getState().nodes.length).toBe(1);
    usePipelineStore.getState().removeNode(id);
    expect(usePipelineStore.getState().nodes.length).toBe(0);
  });

  it('should undo and redo', () => {
    usePipelineStore.getState().pushUndo();
    usePipelineStore.getState().addNode({
      id: '', opId: 'exposure', x: 100, y: 100, params: {}, enabled: true,
    });
    expect(usePipelineStore.getState().nodes.length).toBe(1);
    usePipelineStore.getState().undo();
    expect(usePipelineStore.getState().nodes.length).toBe(0);
    usePipelineStore.getState().redo();
    expect(usePipelineStore.getState().nodes.length).toBe(1);
  });

  it('mutating actions push undo entries automatically (B5)', () => {
    // B5 回归：此前 pushUndo 无任何调用点，undo/redo 栈永远为空。
    usePipelineStore.getState().addNode({
      id: '', opId: 'exposure', x: 0, y: 0, params: {}, enabled: true,
    });
    expect(usePipelineStore.getState().undoStack.length).toBe(1);
    usePipelineStore.getState().undo();
    expect(usePipelineStore.getState().nodes.length).toBe(0);
    usePipelineStore.getState().redo();
    expect(usePipelineStore.getState().nodes.length).toBe(1);
    // updateNodeParams 自动入栈：undo 一次回到上一个参数值
    const id = usePipelineStore.getState().nodes[0].id;
    usePipelineStore.getState().updateNodeParams(id, { exposure: 1.0 });
    expect(usePipelineStore.getState().undoStack.length).toBe(2);
    usePipelineStore.getState().undo();
    expect(usePipelineStore.getState().nodes[0]?.params?.exposure).toBeUndefined();
    // 去重守卫：连续两次相同快照的 pushUndo（无中间变更）只入栈一次
    const len = usePipelineStore.getState().undoStack.length;
    usePipelineStore.getState().pushUndo();
    usePipelineStore.getState().pushUndo();
    expect(usePipelineStore.getState().undoStack.length).toBe(len + 1);
  });

  it('should clear pipeline', () => {
    usePipelineStore.getState().addNode({
      id: '', opId: 'exposure', x: 0, y: 0, params: {}, enabled: true,
    });
    usePipelineStore.getState().clearPipeline();
    expect(usePipelineStore.getState().nodes.length).toBe(0);
    expect(usePipelineStore.getState().edges.length).toBe(0);
    expect(usePipelineStore.getState().selectedNodeId).toBeNull();
    expect(useAppStore.getState().isDirty).toBe(false);
  });

  it('updates node params', () => {
    const id = usePipelineStore.getState().addNode({
      id: '', opId: 'exposure', x: 0, y: 0, params: { exposure: 1.0 }, enabled: true,
    });
    usePipelineStore.getState().updateNodeParams(id, { exposure: 2.0 });
    const node = usePipelineStore.getState().nodes.find((n) => n.id === id);
    expect(node?.data.params.exposure).toBe(2.0);
  });

  it('setNodeParams updates local state immediately and debounces API call', async () => {
    vi.useFakeTimers();
    mockPipelineApi.setParams.mockResolvedValue(undefined);
    const id = usePipelineStore.getState().addNode({
      id: '', opId: 'exposure', x: 0, y: 0, params: { exposure: 1.0 }, enabled: true,
    });

    // Call setNodeParams — local state updates instantly
    usePipelineStore.getState().setNodeParams(id, { exposure: 2.0 });
    const node = usePipelineStore.getState().nodes.find((n) => n.id === id);
    expect(node?.data.params.exposure).toBe(2.0);

    // API should not have been called yet (debounced)
    expect(mockPipelineApi.setParams).not.toHaveBeenCalled();

    // Advance past the 50ms debounce
    vi.advanceTimersByTime(60);
    // Wait for queued microtasks (the async timeout callback)
    await Promise.resolve();

    expect(mockPipelineApi.setParams).toHaveBeenCalledWith(id, { exposure: 2.0 });
    vi.useRealTimers();
  });

  it('setNodeParams updates local state even on API failure', async () => {
    vi.useFakeTimers();
    mockPipelineApi.setParams.mockRejectedValue(new Error('API error'));

    const id = usePipelineStore.getState().addNode({
      id: '', opId: 'exposure', x: 0, y: 0, params: { exposure: 1.0 }, enabled: true,
    });

    // Call setNodeParams — local state updates instantly even though API will fail
    usePipelineStore.getState().setNodeParams(id, { exposure: 2.0 });
    const node = usePipelineStore.getState().nodes.find((n) => n.id === id);
    expect(node?.data.params.exposure).toBe(2.0);

    // Advance past the 50ms debounce so the API call runs
    vi.advanceTimersByTime(60);
    await Promise.resolve();

    // After failed API call, pipelineState should be 'error'
    expect(usePipelineStore.getState().pipelineState).toBe('error');
    // Local params should remain updated (we already set them)
    const nodeAfter = usePipelineStore.getState().nodes.find((n) => n.id === id);
    expect(nodeAfter?.data.params.exposure).toBe(2.0);
    vi.useRealTimers();
  });

  it('setNodeParams flush 后触发预览且不依赖 pipelineId（audit high#3/4/5）', async () => {
    vi.useFakeTimers();
    mockPipelineApi.setParams.mockResolvedValue(undefined);
    useAppStore.setState({ activeFileId: 'file-1' });

    // 默认工作流：pipelineId 为 null
    usePipelineStore.setState({ pipelineId: null });
    const id = usePipelineStore.getState().addNode({
      id: '', opId: 'exposure', x: 0, y: 0, params: {}, enabled: true,
    });
    usePipelineStore.getState().setNodeParams(id, { exposure: 2.0 });
    vi.advanceTimersByTime(60);
    await Promise.resolve();
    expect(mockPreviewApi.request).toHaveBeenCalledTimes(1);
    // 预览请求不带 pipelineId（undefined）→ 后端走 active_pipeline
    expect(mockPreviewApi.request).toHaveBeenCalledWith('file-1', undefined);

    // preset 流程：pipelineId 非空也不得传给 preview（否则渲染 preset 陈旧图快照）
    mockPreviewApi.request.mockClear();
    usePipelineStore.setState({ pipelineId: 'preset-1' });
    usePipelineStore.getState().setNodeParams(id, { exposure: 1.0 });
    vi.advanceTimersByTime(60);
    await Promise.resolve();
    expect(mockPreviewApi.request).toHaveBeenCalledWith('file-1', undefined);
    vi.useRealTimers();
  });

  it('setNodeParams 防抖逐节点队列：跨节点变更互不覆盖（审计 F02）', async () => {
    vi.useFakeTimers();
    mockPipelineApi.setParams.mockResolvedValue(undefined);
    const idA = usePipelineStore.getState().addNode({
      id: '', opId: 'exposure', x: 0, y: 0, params: {}, enabled: true,
    });
    const idB = usePipelineStore.getState().addNode({
      id: '', opId: 'gamma', x: 100, y: 100, params: {}, enabled: true,
    });

    // 同节点连续两次变更 + 另一节点一次变更（50ms 内）
    usePipelineStore.getState().setNodeParams(idA, { exposure: 1.0 });
    usePipelineStore.getState().setNodeParams(idA, { exposure: 2.0 });
    usePipelineStore.getState().setNodeParams(idB, { gamma: 0.5 });

    expect(mockPipelineApi.setParams).not.toHaveBeenCalled();

    vi.advanceTimersByTime(60);
    await Promise.resolve();
    await Promise.resolve();

    // 两个节点的 pending 都被 flush：旧实现单槽覆盖只会发出最后一条
    expect(mockPipelineApi.setParams).toHaveBeenCalledTimes(2);
    expect(mockPipelineApi.setParams).toHaveBeenCalledWith(idA, { exposure: 2.0 });
    expect(mockPipelineApi.setParams).toHaveBeenCalledWith(idB, { gamma: 0.5 });
    vi.useRealTimers();
  });

  it('moveNode 入 undo 栈并 markDirty（审计 F02）', () => {
    useAppStore.getState().setIsDirty(false);
    const id = usePipelineStore.getState().addNode({
      id: '', opId: 'exposure', x: 0, y: 0, params: {}, enabled: true,
    });
    expect(usePipelineStore.getState().undoStack.length).toBe(1);

    usePipelineStore.getState().moveNode(id, { x: 50, y: 60 });
    expect(usePipelineStore.getState().nodes[0].position).toEqual({ x: 50, y: 60 });
    // 入 undo 栈：undo 可回到拖拽前位置
    expect(usePipelineStore.getState().undoStack.length).toBe(2);
    expect(useAppStore.getState().isDirty).toBe(true);
    usePipelineStore.getState().undo();
    expect(usePipelineStore.getState().nodes[0].position).toEqual({ x: 0, y: 0 });
  });

  it('onPreviewUpdated 按 image_id 关联：不匹配当前活动文件时不应用（审计 F02）', () => {
    // 无 image_id（旧事件/本地合成）保持兼容直接应用
    usePipelineStore.getState().onPreviewUpdated({ status: 'ok', image_url: 'http://x/1.png' });
    expect(usePipelineStore.getState().previewImageUrl).toBe('http://x/1.png');

    // 活动文件为 file-1，file-2 的渲染结果不应用（切换文件后不显示旧文件渲染图）
    useAppStore.getState().setActiveFileId('file-1');
    usePipelineStore.getState().onPreviewUpdated({
      status: 'ok', image_id: 'file-2', image_url: 'http://x/2.png',
    });
    expect(usePipelineStore.getState().previewImageUrl).toBe('http://x/1.png');
    expect(usePipelineStore.getState().previewFileId).toBeNull();

    // 匹配当前活动文件时应用并记录 previewFileId
    usePipelineStore.getState().onPreviewUpdated({
      status: 'ok', image_id: 'file-1', image_url: 'http://x/3.png',
    });
    expect(usePipelineStore.getState().previewImageUrl).toBe('http://x/3.png');
    expect(usePipelineStore.getState().previewFileId).toBe('file-1');
  });

  it('clearPreview 清空预览缓存（文件切换时调用，审计 F02）', () => {
    usePipelineStore.setState({ previewImageUrl: 'http://x/1.png', previewFileId: 'file-1' });
    usePipelineStore.getState().clearPreview();
    expect(usePipelineStore.getState().previewImageUrl).toBeNull();
    expect(usePipelineStore.getState().previewFileId).toBeNull();
  });

  it('execute 提交后不立即置 done：完成态由 preview_updated 事件驱动（审计 F11）', async () => {
    mockPipelineApi.execute.mockResolvedValue({ execution_id: 'exec-1' });
    usePipelineStore.setState({ pipelineState: 'idle' });

    await usePipelineStore.getState().execute();

    // 后端仍在渲染（事件未到）——状态保持 computing，不提前 done
    expect(usePipelineStore.getState().pipelineState).toBe('computing');
    // 事件驱动完成
    usePipelineStore.getState().onPreviewUpdated({ status: 'ok', image_url: 'http://x/done.png' });
    expect(usePipelineStore.getState().pipelineState).toBe('done');
  });

  it('execute 失败置 error 并抛出', async () => {
    mockPipelineApi.execute.mockRejectedValue(new Error('graph_empty'));
    usePipelineStore.setState({ pipelineState: 'idle' });
    await expect(usePipelineStore.getState().execute()).rejects.toThrow('graph_empty');
    expect(usePipelineStore.getState().pipelineState).toBe('error');
  });

  it('onPreviewUpdated updates pipelineState and previewImageUrl', () => {
    usePipelineStore.getState().onPreviewUpdated({ status: 'ok', image_url: 'http://example.com/preview.png' });
    expect(usePipelineStore.getState().pipelineState).toBe('done');
    expect(usePipelineStore.getState().previewImageUrl).toBe('http://example.com/preview.png');
  });

  it("disconnectNodes calls API and updates local state on success", async () => {
    mockPipelineApi.disconnectNodes.mockResolvedValue(undefined);
    usePipelineStore.setState({
      edges: [
        { id: "edge-1", source: "a", target: "b", sourceHandle: "out", targetHandle: "in" },
      ],
    });

    await usePipelineStore.getState().disconnectNodes("edge-1");

    expect(mockPipelineApi.disconnectNodes).toHaveBeenCalledWith("edge-1");
    expect(usePipelineStore.getState().edges).toHaveLength(0);
  });

  it("disconnectNodes throws on API error and leaves state unchanged", async () => {
    mockPipelineApi.disconnectNodes.mockRejectedValue(new Error("API error"));
    usePipelineStore.setState({
      edges: [
        { id: "edge-1", source: "a", target: "b", sourceHandle: "out", targetHandle: "in" },
      ],
    });

    await expect(usePipelineStore.getState().disconnectNodes("edge-1")).rejects.toThrow("API error");

    // Edge should still be in local state
    expect(usePipelineStore.getState().edges).toHaveLength(1);
    expect(usePipelineStore.getState().edges[0].id).toBe("edge-1");
  });

  it("copyNode stores result in clipboard on success", async () => {
    const fakeNode = { id: "node-1", op_id: "exposure", params: { exposure: 1.0 }, label: "Exposure", enabled: true, position: { x: 0, y: 0 } };
    mockPipelineApi.copyNode.mockResolvedValue(fakeNode);

    const result = await usePipelineStore.getState().copyNode("some-id");

    expect(mockPipelineApi.copyNode).toHaveBeenCalledWith("some-id");
    expect(result).toEqual(fakeNode);
    expect(usePipelineStore.getState().clipboard).toEqual(fakeNode);
  });

  it("copyNode returns null on failure and leaves clipboard unchanged", async () => {
    mockPipelineApi.copyNode.mockRejectedValue(new Error("API error"));
    // Set clipboard to something first
    usePipelineStore.setState({ clipboard: { previous: "data" } });

    const result = await usePipelineStore.getState().copyNode("some-id");

    expect(result).toBeNull();
    // Clipboard should remain unchanged
    expect(usePipelineStore.getState().clipboard).toEqual({ previous: "data" });
  });

  it("duplicateNode adds new node with offset and marks dirty", async () => {
    const newNode = { id: "node-dup", type: "operator", position: { x: 200, y: 200 }, data: { opId: "exposure", params: {} } };
    mockPipelineApi.duplicateNode.mockResolvedValue(newNode);
    useAppStore.getState().setIsDirty(false);
    expect(useAppStore.getState().isDirty).toBe(false);

    await usePipelineStore.getState().duplicateNode("node-1", { x: 100, y: 100 });

    expect(mockPipelineApi.duplicateNode).toHaveBeenCalledWith("node-1", { x: 100, y: 100 });
    expect(usePipelineStore.getState().nodes).toContainEqual(newNode);
    expect(useAppStore.getState().isDirty).toBe(true);
  });

  it("duplicateNode throws on API error and leaves nodes unchanged", async () => {
    mockPipelineApi.duplicateNode.mockRejectedValue(new Error("API error"));
    usePipelineStore.setState({ nodes: [{ id: "node-1", type: "operator", position: { x: 0, y: 0 }, data: { id: '', opId: 'exposure', x: 0, y: 0, params: {}, enabled: true } }] });
    const nodeCount = usePipelineStore.getState().nodes.length;

    await expect(usePipelineStore.getState().duplicateNode("node-1", { x: 100, y: 100 })).rejects.toThrow("API error");

    expect(usePipelineStore.getState().nodes).toHaveLength(nodeCount);
  });

  it("toggleNode calls API and updates local enabled state", async () => {
    mockPipelineApi.toggleNode.mockResolvedValue(undefined);
    useAppStore.getState().setIsDirty(false);
    usePipelineStore.setState({
      nodes: [{ id: "node-1", type: "operator", position: { x: 0, y: 0 }, data: { id: '', opId: 'exposure', x: 0, y: 0, params: {}, enabled: true }, enabled: true }],
    });
    expect(useAppStore.getState().isDirty).toBe(false);

    await usePipelineStore.getState().toggleNode("node-1", false);

    expect(mockPipelineApi.toggleNode).toHaveBeenCalledWith("node-1", false);
    const node = usePipelineStore.getState().nodes.find((n) => n.id === "node-1");
    expect(node?.enabled).toBe(false);
    expect(node?.data?.enabled).toBe(false);
    expect(useAppStore.getState().isDirty).toBe(true);
  });

  // --- F06/F11 序列化契约回归：saveGraph/savePipelineAs 发送 PersistedGraph 形状 ---

  it("saveGraph sends PersistedGraph shape: format_version + src/dst edges (F06/F11)", async () => {
    mockPipelineApi.setGraph.mockResolvedValue("ok");
    usePipelineStore.setState({
      pipelineName: "My Pipeline",
      pipelineCreatedAt: 1000,
      nodes: [
        {
          id: "n1", type: "operator", position: { x: 10, y: 20 },
          data: { id: "n1", opId: "exposure", x: 10, y: 20, params: { exposure: 1.5 }, enabled: true },
          op_id: "exposure", params: { exposure: 1.5 }, enabled: true, label: "Exposure",
        },
      ],
      edges: [
        { id: "e1", source: "n1", target: "n2", sourceHandle: "out", targetHandle: "in" },
      ],
    });

    await usePipelineStore.getState().saveGraph();

    expect(mockPipelineApi.setGraph).toHaveBeenCalledTimes(1);
    const arg = mockPipelineApi.setGraph.mock.calls[0][0];
    // format_version 必填（后端 serde 无默认值，缺失即反序列化失败）
    expect(arg.format_version).toBe(1);
    // 节点为 PersistedNode 形状（顶层 op_id/params/label/enabled/position）
    expect(arg.nodes[0]).toEqual(expect.objectContaining({
      id: "n1", op_id: "exposure", params: { exposure: 1.5 },
      label: "Exposure", enabled: true, position: { x: 10, y: 20 },
    }));
    // 不携带 React Flow 专属字段
    expect(arg.nodes[0]).not.toHaveProperty("type");
    expect(arg.nodes[0]).not.toHaveProperty("data");
    // 边为 PersistedEdge 形状（src/dst），非 React Flow 的 source/target
    expect(arg.edges[0]).toEqual(expect.objectContaining({
      id: "e1", src: "n1", src_port: "out", dst: "n2", dst_port: "in",
    }));
    expect(arg.edges[0]).not.toHaveProperty("source");
    expect(arg.edges[0]).not.toHaveProperty("target");
    expect(useAppStore.getState().isDirty).toBe(false);
  });

  it("saveGraph falls back to data fields when top-level node fields are absent", async () => {
    mockPipelineApi.setGraph.mockResolvedValue("ok");
    // 旧形态节点：仅 data（V1 addNode 产物，无顶层 op_id/enabled/params）
    usePipelineStore.setState({
      nodes: [
        {
          id: "legacy", type: "operator", position: { x: 1, y: 2 },
          data: { id: "legacy", opId: "gamma", x: 1, y: 2, params: { gamma: 0.8 }, enabled: false },
        },
      ],
      edges: [],
    });

    await usePipelineStore.getState().saveGraph();

    const arg = mockPipelineApi.setGraph.mock.calls[0][0];
    expect(arg.nodes[0]).toEqual(expect.objectContaining({
      id: "legacy", op_id: "gamma", params: { gamma: 0.8 }, enabled: false, position: { x: 1, y: 2 },
    }));
  });

  it("savePipelineAs sends PersistedGraph shape (F06/F11)", async () => {
    mockPipelineApi.save.mockResolvedValue("preset-1");
    usePipelineStore.setState({
      nodes: [
        {
          id: "n1", type: "operator", position: { x: 0, y: 0 },
          data: { id: "n1", opId: "exposure", x: 0, y: 0, params: {}, enabled: true },
          op_id: "exposure", enabled: true,
        },
      ],
      edges: [{ id: "e1", source: "n1", target: "n2" }],
    });

    await usePipelineStore.getState().savePipelineAs("Copy");

    expect(mockPipelineApi.save).toHaveBeenCalledTimes(1);
    const [name, , graph] = mockPipelineApi.save.mock.calls[0] as [
      string, unknown,
      { format_version: number; nodes: Array<Record<string, unknown>>; edges: Array<Record<string, unknown>> },
    ];
    expect(name).toBe("Copy");
    expect(graph.format_version).toBe(1);
    expect(graph.nodes[0]).toEqual(expect.objectContaining({ id: "n1", op_id: "exposure", enabled: true }));
    expect(graph.edges[0]).toEqual(expect.objectContaining({ src: "n1", dst: "n2" }));
  });

  it("undo sends PersistedGraph shape like saveGraph (F06/F11)", async () => {
    mockPipelineApi.setGraph.mockResolvedValue("ok");
    usePipelineStore.setState({
      nodes: [
        {
          id: "n1", type: "operator", position: { x: 0, y: 0 },
          data: { id: "n1", opId: "exposure", x: 0, y: 0, params: {}, enabled: true },
          op_id: "exposure", enabled: true,
        },
      ],
      edges: [{ id: "e1", source: "n1", target: "n2", sourceHandle: "out" }],
    });
    usePipelineStore.getState().pushUndo();
    usePipelineStore.getState().addNode({
      id: '', opId: 'exposure', x: 100, y: 100, params: {}, enabled: true,
    });
    await usePipelineStore.getState().undo();

    expect(mockPipelineApi.setGraph).toHaveBeenCalledTimes(1);
    const arg = mockPipelineApi.setGraph.mock.calls[0][0];
    expect(arg.format_version).toBe(1);
    expect(arg.edges[0]).toEqual(expect.objectContaining({ src: "n1", src_port: "out", dst: "n2" }));
    expect(arg.nodes[0]).not.toHaveProperty("type");
  });

  it("loadGraph converts PersistedGraph nodes/edges to frontend shape (F11)", async () => {
    mockPipelineApi.getGraph.mockResolvedValue({
      format_version: 1,
      nodes: [
        { id: "n1", op_id: "exposure", params: { exposure: 1.5 }, label: "Exposure", enabled: true, position: { x: 10, y: 20 } },
        { id: "n2", op_id: "gamma", params: {}, label: null, enabled: false, position: null },
      ],
      edges: [{ id: "e1", src: "n1", src_port: "out", dst: "n2", dst_port: "in" }],
    });
    useAppStore.getState().setIsDirty(true);

    await usePipelineStore.getState().loadGraph();

    // 节点补上 React Flow 必需 type/data（PipelineNode 契约）
    const nodes = usePipelineStore.getState().nodes;
    expect(nodes).toHaveLength(2);
    expect(nodes[0].type).toBe("operator");
    expect(nodes[0].data).toEqual(expect.objectContaining({
      id: "n1", opId: "exposure", params: { exposure: 1.5 }, enabled: true, x: 10, y: 20,
    }));
    expect(nodes[0].position).toEqual({ x: 10, y: 20 });
    expect(nodes[0].label).toBe("Exposure");
    // position 缺失 → 回退 (0,0)，label null → undefined
    expect(nodes[1].position).toEqual({ x: 0, y: 0 });
    expect(nodes[1].label).toBeUndefined();
    expect(nodes[1].enabled).toBe(false);
    // 边转换为 React Flow 形状（source/target），src/dst 双写保留
    const edges = usePipelineStore.getState().edges;
    expect(edges[0]).toEqual(expect.objectContaining({
      source: "n1", target: "n2", sourceHandle: "out", targetHandle: "in",
      source_node: "n1", target_node: "n2",
    }));
    expect(useAppStore.getState().isDirty).toBe(false);
  });

  it("loadPipeline converts PersistedGraph nodes to frontend shape (F11)", async () => {
    mockPipelineApi.load.mockResolvedValue({
      format_version: 1,
      nodes: [{ id: "p1", op_id: "denoise", params: {}, label: "Denoise", enabled: true, position: { x: 5, y: 6 } }],
      edges: [],
    });

    await usePipelineStore.getState().loadPipeline("preset-1");

    const nodes = usePipelineStore.getState().nodes;
    expect(nodes[0].type).toBe("operator");
    expect(nodes[0].data.opId).toBe("denoise");
    expect(nodes[0].op_id).toBe("denoise");
    expect(usePipelineStore.getState().pipelineId).toBe("preset-1");
  });

  it("getStatus 透传后端形状：state='running' + node_count/edge_count、无 node_states（审计 F11）", async () => {
    // 后端 PipelineStatusResponse（pipeline.rs）实际形状：state 取 idle|running|done|error，
    // 字段为 node_count/edge_count——node_states 从不返回
    mockPipelineApi.status.mockResolvedValue({
      state: "running", node_count: 3, edge_count: 2, execution_time_ms: 12, error_summary: null,
    });

    const s = await usePipelineStore.getState().getStatus();

    expect(mockPipelineApi.status).toHaveBeenCalledTimes(1);
    expect(s.state).toBe("running");
    expect(s.node_count).toBe(3);
    expect(s.edge_count).toBe(2);
    // 类型契约：node_states 为可选（后端响应无此字段）
    expect(s.node_states).toBeUndefined();
    expect(s).not.toHaveProperty("node_states");
  });

  it("PipelineStatus 类型接受后端形状（'running' 合法、node_states 可缺省）（审计 F11）", () => {
    // 编译期契约：'running' 在联合类型内、node_states 可缺省、补 node_count/edge_count
    const backendShape: PipelineStatus = {
      state: "running",
      node_count: 2,
      edge_count: 1,
      execution_time_ms: 5,
    };
    expect(backendShape.state).toBe("running");
    expect(backendShape.node_states).toBeUndefined();
    // 兼容：前端本地状态机的 'computing' 仍合法
    const localShape: PipelineStatus = { state: "computing", progress: 50 };
    expect(localShape.state).toBe("computing");
  });

  it("getLogs passes through backend LogEntry shape (ts/code contract, F11)", async () => {
    const backendEntry = {
      ts: 1710000000000, level: "info", code: "op_process",
      message: "processed", node_id: "n1", duration_ms: 12,
    };
    mockPipelineApi.logs.mockResolvedValue([backendEntry]);

    const logs = await usePipelineStore.getState().getLogs(10);

    expect(mockPipelineApi.logs).toHaveBeenCalledWith(10);
    expect(logs).toEqual([backendEntry]);
    // 契约断言：后端形状为 ts/code（非 timestamp）
    expect(logs[0].ts).toBe(1710000000000);
    expect(logs[0].code).toBe("op_process");
    expect(logs[0]).not.toHaveProperty("timestamp");
  });
});

describe('useSettingsStore', () => {
  beforeEach(() => {
    mockSettingsApi.get.mockReset();
    mockSettingsApi.set.mockReset();
    useSettingsStore.getState().resetSettings();
    useSettingsStore.setState({ hasLoaded: false });
  });

  it('updates settings', () => {
    useSettingsStore.getState().setSettings({ smartDebounceMs: 200 });
    expect(useSettingsStore.getState().settings.smartDebounceMs).toBe(200);
  });

  it('should reset settings to defaults', () => {
    useSettingsStore.getState().setSettings({ smartDebounceMs: 999 });
    useSettingsStore.getState().resetSettings();
    expect(useSettingsStore.getState().settings.smartDebounceMs).toBe(100);
  });

  it('updates multiple settings at once', () => {
    useSettingsStore.getState().setSettings({
      rawEngine: 'libraw_rs',
      defaultOutputFormat: 'avif',
      showGrid: false,
    });
    const s = useSettingsStore.getState().settings;
    expect(s.rawEngine).toBe('libraw_rs');
    expect(s.defaultOutputFormat).toBe('avif');
    expect(s.showGrid).toBe(false);
  });

  it('loadSettings 从后端拉取真实配置并标记 hasLoaded（审计 F02）', async () => {
    mockSettingsApi.get.mockResolvedValue({
      gps_provider: 'google',
      gps_api_keys: { google: 'key-1' },
      smart_debounce_ms: 250,
      thumbnail_cache_mb: 200,
      raw_engine: 'lib_raw',
      default_output_format: 'avif',
      default_output_dir: null,
      default_jxl_effort: 5,
      default_jxl_distance: 2.0,
      default_avif_quality: 80,
      default_heif_quality: 70,
      theme: 'light',
      language: 'zh-CN',
      preview_cache_mb: null,
      auto_clear_cache: null,
      worker_threads: null,
      gpu_acceleration: null,
      default_jpeg_quality: null,
      plugin_directory: null,
      log_level: null,
      max_log_size_mb: null,
    });
    await useSettingsStore.getState().loadSettings();
    const s = useSettingsStore.getState().settings;
    expect(s.smartDebounceMs).toBe(250);
    expect(s.thumbnailCacheMb).toBe(200);
    expect(s.rawEngine).toBe('libraw');
    expect(s.themeMode).toBe('light');
    expect(s.language).toBe('zh-CN');
    expect(useSettingsStore.getState().hasLoaded).toBe(true);
  });

  it('loadSettings 失败保持 hasLoaded=false 以便下次重试（审计 F02）', async () => {
    mockSettingsApi.get.mockRejectedValue(new Error('backend down'));
    const warn = vi.spyOn(console, 'warn').mockImplementation(() => {});
    await useSettingsStore.getState().loadSettings();
    expect(useSettingsStore.getState().hasLoaded).toBe(false);
    expect(warn).toHaveBeenCalled();
    warn.mockRestore();
  });

  it('saveSettings 只发送管理字段（审计 F15 合并语义 + F31 补齐字段纳入管理）', async () => {
    mockSettingsApi.set.mockResolvedValue(undefined);
    useSettingsStore.getState().updateSetting('themeMode', 'light');
    await useSettingsStore.getState().saveSettings();
    const patch = mockSettingsApi.set.mock.calls[0][0];
    expect(patch.theme).toBe('light');
    // F31：规格补齐后 worker_threads/preview_cache_mb/log_level 已纳入
    // SettingsDialog 管理列表（toBackend 发送），不再是省略字段
    expect(patch).toHaveProperty('worker_threads');
    expect(patch).toHaveProperty('preview_cache_mb');
    expect(patch).toHaveProperty('log_level');
    expect(useSettingsStore.getState().isDirty).toBe(false);
  });
});

describe('useOverrideStore', () => {
  beforeEach(() => {
    useOverrideStore.setState({ images: {}, activeImageId: null, enabled: false });
  });

  it('should set and remove overrides', () => {
    useOverrideStore.getState().setOverride('node1', 'img1', 'exposure', 2.0, 0.0);
    expect(useOverrideStore.getState().hasOverride('node1', 'img1', 'exposure')).toBe(true);
    useOverrideStore.getState().removeOverride('node1', 'img1', 'exposure');
    expect(useOverrideStore.getState().hasOverride('node1', 'img1', 'exposure')).toBe(false);
  });

  it('should get effective value', () => {
    useOverrideStore.getState().setOverride('node1', 'img1', 'exposure', 1.5, 0.0);
    const val = useOverrideStore.getState().getEffectiveValue('node1', 'img1', 'exposure', 0.0);
    expect(val).toBe(1.5);
    const noVal = useOverrideStore.getState().getEffectiveValue('node1', 'img1', 'gamma', 1.0);
    expect(noVal).toBe(1.0);
  });

  it('should clear overrides for an image', () => {
    useOverrideStore.getState().setOverride('node1', 'img1', 'exposure', 2.0, 0.0);
    useOverrideStore.getState().setOverride('node1', 'img1', 'gamma', 1.5, 1.0);
    useOverrideStore.getState().clearOverrides('node1', 'img1');
    expect(useOverrideStore.getState().hasOverride('node1', 'img1', 'exposure')).toBe(false);
    expect(useOverrideStore.getState().hasOverride('node1', 'img1', 'gamma')).toBe(false);
  });

  it('should keep overrides isolated by nodeId（审计 F03）', () => {
    // 同一参数 key 在不同节点上各自键控，互不串值
    useOverrideStore.getState().setOverride('nodeA', 'img1', 'exposure', 2.0, 0.0);
    useOverrideStore.getState().setOverride('nodeB', 'img1', 'exposure', 3.0, 0.0);
    expect(useOverrideStore.getState().getEffectiveValue('nodeA', 'img1', 'exposure', 0.0)).toBe(2.0);
    expect(useOverrideStore.getState().getEffectiveValue('nodeB', 'img1', 'exposure', 0.0)).toBe(3.0);
    expect(useOverrideStore.getState().hasOverride('nodeA', 'img1', 'gamma')).toBe(false);
    // 清除 nodeA 不影响 nodeB
    useOverrideStore.getState().clearOverrides('nodeA', 'img1');
    expect(useOverrideStore.getState().hasOverride('nodeA', 'img1', 'exposure')).toBe(false);
    expect(useOverrideStore.getState().hasOverride('nodeB', 'img1', 'exposure')).toBe(true);
  });

  it('should keep overrides isolated by imageId', () => {
    useOverrideStore.getState().setOverride('node1', 'imgA', 'exposure', 2.0, 0.0);
    useOverrideStore.getState().setOverride('node1', 'imgB', 'exposure', 4.0, 0.0);
    expect(useOverrideStore.getState().getEffectiveValue('node1', 'imgA', 'exposure', 0.0)).toBe(2.0);
    expect(useOverrideStore.getState().getEffectiveValue('node1', 'imgB', 'exposure', 0.0)).toBe(4.0);
  });
});

// 审计 F02：V1 前端模拟批处理子系统（jobs/createJob/addToQueue/startBatch/
// pauseBatch/cancelBatch/retryFailed/getJobProgress/logEntries）已整体删除——
// 生产零消费者（仅测试引用）。以下为 V2 批处理契约的冒烟回归：
describe('useBatchStore', () => {
  beforeEach(() => {
    useBatchStore.setState({
      queue: [], status: null, isRunning: false, isPaused: false,
      isLoading: false, error: null, params: { concurrency: 4, retryCount: 3, retryDelaySec: 5, onError: 'pause' },
    });
  });

  it('onBatchProgress 驱动队列状态（终态标注与补全）', () => {
    const store = useBatchStore.getState();
    store.onBatchProgress({
      state: 'running', done: 1, total: 2, success: 1, failed: 0,
      current_file: 'f2', elapsed_sec: 1, eta_sec: 5,
      stages: [{ name: 'decode', state: 'done', progress: 100 }],
      item_statuses: [{ file_id: 'f1', status: 'done' }],
    });
    let s = useBatchStore.getState();
    expect(s.isRunning).toBe(true);
    expect(s.status?.done).toBe(1);
    // 队列初始为空：事件中的 current_file 会补全进队列（processing 态）
    expect(s.queue.map((i) => i.file_id)).toEqual(['f2']);
    expect(s.queue[0]?.status).toBe('processing');

    // 终态：current_file 未标注项按完成处理（completed 批）
    store.onBatchProgress({
      state: 'completed', done: 2, total: 2, success: 2, failed: 0,
      current_file: 'f2', elapsed_sec: 2, eta_sec: null,
      stages: [], item_statuses: [],
    });
    s = useBatchStore.getState();
    expect(s.isRunning).toBe(false);
    expect(s.isPaused).toBe(false);
    expect(s.queue.every((i) => i.status === 'success')).toBe(true);
  });

  it('addLog 写入统一日志通道 useLogStore（无镜像 logs 数组）', () => {
    const before = useBatchStore.getState();
    expect((before as unknown as Record<string, unknown>).logs).toBeUndefined();
    useBatchStore.getState().addLog({ level: 'info', code: 'test', message: 'hello' });
    expect(useLogStore.getState().byCode('test').length).toBeGreaterThan(0);
  });
});

describe('usePluginStore', () => {
  beforeEach(() => {
    usePluginStore.setState({
      plugins: [],
      filteredPlugins: [],
      searchQuery: '',
      selectedCategory: null,
      schemas: {},
    });
  });

  it('sets plugins and filteredPlugins on loadPlugins', async () => {
    const testPlugins = [
      { id: 'denoise', name: 'Denoise', description: 'Reduces noise', category: 'Filter' as const, params: [], inputPorts: ['in'], outputPorts: ['out'], version: '1.0' },
    ];
    mockOperatorsApi.list.mockResolvedValue(testPlugins);
    await usePluginStore.getState().loadPlugins();
    expect(usePluginStore.getState().plugins).toEqual(testPlugins);
    expect(usePluginStore.getState().filteredPlugins).toEqual(testPlugins);
  });

  it('filters plugins by search query', () => {
    const testPlugins = [
      { id: 'denoise', name: 'Denoise', description: 'Noise reduction', category: 'Filter' as const, params: [], inputPorts: ['in'], outputPorts: ['out'], version: '1.0' },
      { id: 'exposure', name: 'Exposure', description: 'Exposure adjustment', category: 'Filter' as const, params: [], inputPorts: ['in'], outputPorts: ['out'], version: '1.0' },
    ];
    usePluginStore.setState({ plugins: testPlugins });
    usePluginStore.getState().setSearch('denoise');
    expect(usePluginStore.getState().filteredPlugins).toHaveLength(1);
    expect(usePluginStore.getState().filteredPlugins[0].id).toBe('denoise');
  });

  it('filters plugins by category', () => {
    const testPlugins = [
      { id: 'blur', name: 'Blur', description: 'Blur filter', category: 'Filter' as const, params: [], inputPorts: ['in'], outputPorts: ['out'], version: '1.0' },
      { id: 'rotate', name: 'Rotate', description: 'Rotate transform', category: 'Transform' as const, params: [], inputPorts: ['in'], outputPorts: ['out'], version: '1.0' },
    ];
    usePluginStore.setState({ plugins: testPlugins });
    usePluginStore.getState().setSelectedCategory('Filter');
    expect(usePluginStore.getState().filteredPlugins).toHaveLength(1);
    expect(usePluginStore.getState().filteredPlugins[0].id).toBe('blur');
  });

  it('clears search when query is empty', () => {
    const testPlugins = [
      { id: 'denoise', name: 'Denoise', description: 'Noise reduction', category: 'Filter' as const, params: [], inputPorts: ['in'], outputPorts: ['out'], version: '1.0' },
    ];
    usePluginStore.setState({ plugins: testPlugins });
    usePluginStore.getState().setSearch('denoise');
    expect(usePluginStore.getState().filteredPlugins).toHaveLength(1);
    usePluginStore.getState().setSearch('');
    expect(usePluginStore.getState().filteredPlugins === usePluginStore.getState().plugins).toBe(true);
  });

  it('handles loadPlugins API failure gracefully', async () => {
    mockOperatorsApi.list.mockRejectedValue(new Error('API error'));
    const initial = usePluginStore.getState().plugins;
    await usePluginStore.getState().loadPlugins();
    expect(usePluginStore.getState().plugins).toEqual(initial);
    expect(usePluginStore.getState().plugins).toEqual([]);
  });

  it('loadPlugins 正确设置 isLoading（成功/失败都复位，审计 F02）', async () => {
    usePluginStore.setState({ isLoading: false });
    mockOperatorsApi.list.mockResolvedValue([]);
    const pending = usePluginStore.getState().loadPlugins();
    // 请求在途时 loading 为 true（PluginBrowser 的 Spinner 由此驱动）
    expect(usePluginStore.getState().isLoading).toBe(true);
    await pending;
    expect(usePluginStore.getState().isLoading).toBe(false);

    // 失败路径同样复位
    mockOperatorsApi.list.mockRejectedValue(new Error('API error'));
    const pending2 = usePluginStore.getState().loadPlugins();
    expect(usePluginStore.getState().isLoading).toBe(true);
    await pending2;
    expect(usePluginStore.getState().isLoading).toBe(false);
  });

  it('loads schema via loadSchema', async () => {
    const testOperatorSchema = {
      op_id: 'exposure',
      display_name: 'Exposure',
      description: 'Exposure adjustment',
      icon: 'adjust',
      color: '#ff0000',
      tags: [],
      inputs: [],
      outputs: [],
      parameters: [
        { key: 'exposure', label: 'Exposure', widget: 'slider' as const, default: 0.0, min: -5, max: 5, step: 0.1, group: 'Basic' },
      ],
      groups: [{ name: 'Basic', collapsed: false }],
    };
    mockOperatorsApi.schema.mockResolvedValue(testOperatorSchema);

    await usePluginStore.getState().loadSchema('exposure');
    const schemas = usePluginStore.getState().schemas;
    expect(schemas['exposure']).toBeDefined();
    expect(schemas['exposure'].length).toBe(1);
    expect(schemas['exposure'][0].key).toBe('exposure');
    expect(schemas['exposure'][0].type).toBe('f32');
    expect(schemas['exposure'][0].default_value).toBe(0.0);
  });

  it('normalizes PascalCase backend widget names to ParamType', async () => {
    // 产品 bug B1 回归：后端 operators_schema 发送 "Slider"/"Bool"/"Enum"/"Text"
    // 等 PascalCase widget 名 —— 契约修复前全部落空渲染为文本输入。
    const testOperatorSchema = {
      op_id: 'exposure',
      display_name: 'Exposure',
      description: 'Exposure adjustment',
      icon: 'adjust',
      color: '#ff0000',
      tags: [],
      inputs: [],
      outputs: [],
      parameters: [
        { key: 'ev', label: 'EV', widget: 'Slider', default: 0.0, min: -5, max: 5, step: 0.01, group: 'Basic' },
        { key: 'flip_h', label: 'Flip H', widget: 'Bool', default: false, group: 'Basic' },
        { key: 'mode', label: 'Mode', widget: 'Enum', default: 'a', enum_values: ['a', 'b'], group: 'Basic' },
        { key: 'name', label: 'Name', widget: 'Text', default: '', group: 'Basic' },
        { key: 'curve', label: 'Curve', widget: 'Curve', default: [], group: 'Basic' },
      ],
      groups: [{ name: 'Basic', collapsed: false }],
    };
    mockOperatorsApi.schema.mockResolvedValue(testOperatorSchema);

    await usePluginStore.getState().loadSchema('exposure');
    const schemas = usePluginStore.getState().schemas['exposure'];
    expect(schemas).toBeDefined();
    const byKey = Object.fromEntries(schemas!.map((p) => [p.key, p.type]));
    expect(byKey['ev']).toBe('f32');
    expect(byKey['flip_h']).toBe('bool');
    expect(byKey['mode']).toBe('enum');
    expect(byKey['name']).toBe('string');
    expect(byKey['curve']).toBe('curve');
  });
});

describe('useToastStore', () => {
  beforeEach(() => {
    useToastStore.setState({ toasts: [] });
  });

  it('adds a toast', () => {
    useToastStore.getState().showToast({ type: 'info', title: 'Hello' });
    expect(useToastStore.getState().toasts).toHaveLength(1);
  });

  it('dismisses a toast by id', () => {
    useToastStore.getState().showToast({ type: 'info', title: 'Dismiss me' });
    const toast = useToastStore.getState().toasts[0];
    useToastStore.getState().dismissToast(toast.id);
    expect(useToastStore.getState().toasts).toHaveLength(0);
  });

  it('deduplicates by title', () => {
    useToastStore.getState().showToast({ type: 'info', title: 'Duplicate' });
    useToastStore.getState().showToast({ type: 'info', title: 'Duplicate' });
    expect(useToastStore.getState().toasts).toHaveLength(1);
  });

  it('caps max toasts at 5', () => {
    for (let i = 0; i < 6; i++) {
      useToastStore.getState().showToast({ type: 'info', title: `Toast ${i}` });
    }
    expect(useToastStore.getState().toasts.length).toBeLessThanOrEqual(5);
  });

  it('auto-dismisses after duration', () => {
    vi.useFakeTimers();
    useToastStore.getState().showToast({ type: 'info', title: 'Auto', duration: 100 });
    expect(useToastStore.getState().toasts).toHaveLength(1);
    vi.advanceTimersByTime(100);
    expect(useToastStore.getState().toasts).toHaveLength(0);
    vi.useRealTimers();
  });
});

/**
 * 审计 F28：旧测试渲染硬编码 div 自证自答——GroupChips 组件从未被测。
 * 以下真渲染 frontend/src/components/filmstrip/GroupChips.tsx，
 * 断言真实行为：组列表渲染（名称+文件计数）、点击切换选中、空态、添加按钮。
 */
describe('GroupChips', () => {
  beforeEach(() => {
    useFilmstripStore.setState({
      ...useFilmstripStore.getInitialState(),
      groups: [],
      activeGroupId: null,
    });
    vi.clearAllMocks();
  });

  const group = (id: string, name: string, fileIds: string[] = []) => ({
    id,
    name,
    fileIds,
    file_ids: fileIds,
    createdAt: Date.now(),
    created_at: Date.now(),
  });

  it('组列表真实渲染：chip 显示组名与文件计数', () => {
    useFilmstripStore.setState({
      ...useFilmstripStore.getInitialState(),
      groups: [group('g1', 'Favorites', ['f1', 'f2']), group('g2', 'RAW')],
    });
    const { getByTestId } = render(<GroupChips />);

    const chip1 = getByTestId('group-chip-g1');
    expect(chip1).toBeTruthy();
    expect(chip1.textContent).toContain('Favorites');
    // 文件计数（group.file_ids.length）
    expect(chip1.textContent).toContain('2');
    const chip2 = getByTestId('group-chip-g2');
    expect(chip2.textContent).toContain('RAW');
    expect(chip2.textContent).toContain('0');
  });

  it('点击 chip 切换 activeGroupId（store 真实状态），再点取消', () => {
    useFilmstripStore.setState({
      ...useFilmstripStore.getInitialState(),
      groups: [group('g1', 'Favorites')],
    });
    const { getByTestId } = render(<GroupChips />);

    fireEvent.click(getByTestId('group-chip-g1'));
    expect(useFilmstripStore.getState().activeGroupId).toBe('g1');

    // 再次点击同一 chip → 取消选中
    fireEvent.click(getByTestId('group-chip-g1'));
    expect(useFilmstripStore.getState().activeGroupId).toBeNull();
  });

  it('空态：无分组时显示添加按钮', () => {
    const { getByTestId, queryByTestId } = render(<GroupChips />);
    expect(getByTestId('group-add')).toBeTruthy();
    expect(queryByTestId('group-chip-')).toBeNull();
  });

  it('添加按钮：prompt 取名 → createGroup 走 groupsApi 并渲染新组', async () => {
    mockGroupsApi.create.mockResolvedValue('new-group-1');
    const promptSpy = vi.spyOn(window, 'prompt').mockReturnValue('Trip 2026');
    const { getByTestId, findByTestId } = render(<GroupChips />);

    fireEvent.click(getByTestId('group-add'));

    expect(promptSpy).toHaveBeenCalledWith('Group name:');
    expect(mockGroupsApi.create).toHaveBeenCalledWith('Trip 2026', []);
    // store 异步追加后新 chip 出现（真实组件渲染新组）
    const chip = await findByTestId('group-chip-new-group-1');
    expect(chip.textContent).toContain('Trip 2026');
    promptSpy.mockRestore();
  });
});


describe('useBatchStore — onBatchProgress', () => {
  beforeEach(() => {
    useBatchStore.setState(useBatchStore.getInitialState());
  });

  it('should deduplicate queue items by file_id', () => {
    const store = useBatchStore.getState();
    store.onBatchProgress({
      state: 'running', done: 1, total: 5, success: 0, failed: 0,
      current_file: 'file-1', elapsed_sec: 2, eta_sec: 10,
      stages: [], batch_id: 'batch-1',
    });
    expect(useBatchStore.getState().queue.length).toBe(1);

    // Same file_id → should update not add
    store.onBatchProgress({
      state: 'running', done: 3, total: 5, success: 0, failed: 0,
      current_file: 'file-1', elapsed_sec: 4, eta_sec: 6,
      stages: [], batch_id: 'batch-1',
    });
    expect(useBatchStore.getState().queue.length).toBe(1);
  });

  it('should add different file_ids as separate queue items', () => {
    useBatchStore.setState(useBatchStore.getInitialState());
    const store = useBatchStore.getState();
    store.onBatchProgress({
      state: 'running', done: 1, total: 5, success: 0, failed: 0,
      current_file: 'file-1', elapsed_sec: 2, eta_sec: 10,
      stages: [], batch_id: 'batch-1',
    });
    store.onBatchProgress({
      state: 'running', done: 2, total: 5, success: 0, failed: 0,
      current_file: 'file-2', elapsed_sec: 4, eta_sec: 6,
      stages: [], batch_id: 'batch-1',
    });
    expect(useBatchStore.getState().queue.length).toBe(2);
  });

  it('should update item progress from 0 to 100', () => {
    const store = useBatchStore.getState();
    store.onBatchProgress({
      state: 'running', done: 0, total: 5, success: 0, failed: 0,
      current_file: 'file-1', elapsed_sec: 0, eta_sec: 30,
      stages: [], batch_id: 'batch-1',
    });
    store.onBatchProgress({
      state: 'completed', done: 5, total: 5, success: 5, failed: 0,
      current_file: 'file-1', elapsed_sec: 15, eta_sec: 0,
      stages: [], batch_id: 'batch-1',
    });
    const item = useBatchStore.getState().queue[0];
    expect(item.progress).toBe(100);
    expect(item.status).toBe('success');
  });
});
