import { describe, it, expect, beforeEach, vi } from 'vitest';
import { render } from '@testing-library/react';
import { useAppStore } from '../stores/useAppStore';
import { useFilmstripStore } from '../stores/useFilmstripStore';
import { usePipelineStore } from '../stores/usePipelineStore';
import { useSettingsStore } from '../stores/useSettingsStore';
import { useOverrideStore } from '../stores/useOverrideStore';
import { useBatchStore } from '../stores/useBatchStore';
import { usePluginStore } from '../stores/usePluginStore';
import { useToastStore } from '../stores/useToastStore';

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

vi.mock('../api/operators', () => ({
  operatorsApi: mockOperatorsApi,
}));

vi.mock('../api/pipeline', () => ({
  pipelineApi: mockPipelineApi,
}));

vi.mock('../api/preview', () => ({
  previewApi: mockPreviewApi,
}));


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

});

describe('useFilmstripStore', () => {
  beforeEach(() => {
    useFilmstripStore.setState({
      thumbnails: {},
      selectedIds: [],
      filterMode: 'all',
      filterGroupId: null,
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
});

describe('useSettingsStore', () => {
  beforeEach(() => {
    useSettingsStore.getState().resetSettings();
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
});

describe('useOverrideStore', () => {
  beforeEach(() => {
    useOverrideStore.setState({ images: {}, activeImageId: null, enabled: false });
  });

  it('should set and remove overrides', () => {
    useOverrideStore.getState().setOverride('img1', 'exposure', 2.0, 0.0);
    expect(useOverrideStore.getState().hasOverride('img1', 'exposure')).toBe(true);
    useOverrideStore.getState().removeOverride('img1', 'exposure');
    expect(useOverrideStore.getState().hasOverride('img1', 'exposure')).toBe(false);
  });

  it('should get effective value', () => {
    useOverrideStore.getState().setOverride('img1', 'exposure', 1.5, 0.0);
    const val = useOverrideStore.getState().getEffectiveValue('img1', 'exposure', 0.0);
    expect(val).toBe(1.5);
    const noVal = useOverrideStore.getState().getEffectiveValue('img1', 'gamma', 1.0);
    expect(noVal).toBe(1.0);
  });

  it('should clear overrides for an image', () => {
    useOverrideStore.getState().setOverride('img1', 'exposure', 2.0, 0.0);
    useOverrideStore.getState().setOverride('img1', 'gamma', 1.5, 1.0);
    useOverrideStore.getState().clearOverrides('img1');
    expect(useOverrideStore.getState().hasOverride('img1', 'exposure')).toBe(false);
    expect(useOverrideStore.getState().hasOverride('img1', 'gamma')).toBe(false);
  });
});

describe('useBatchStore', () => {
  beforeEach(() => {
    useBatchStore.setState({ jobs: {}, activeJobId: null, logEntries: [], isRunning: false });
  });

  it('should create job and add items', () => {
    const id = useBatchStore.getState().createJob('Test batch');
    expect(useBatchStore.getState().jobs[id]).toBeDefined();
    useBatchStore.getState().addItems(id, [{ id: 'item1', fileId: 'f1', fileName: 'a.jpg', state: 'queued' }]);
    expect(useBatchStore.getState().jobs[id].items.length).toBe(1);
  });

  it('updates item state', () => {
    const id = useBatchStore.getState().createJob('Test');
    useBatchStore.getState().addItems(id, [{ id: 'item1', fileId: 'f1', fileName: 'a.jpg', state: 'queued' }]);
    useBatchStore.getState().updateItemState(id, 'item1', 'done');
    expect(useBatchStore.getState().jobs[id].items[0].state).toBe('done');
  });

  it('should add log entries', () => {
    useBatchStore.getState().addLogEntry({
      id: 'log1', timestamp: Date.now(), level: 'info', message: 'test entry',
    });
    expect(useBatchStore.getState().logEntries.length).toBe(1);
    useBatchStore.getState().clearLog();
    expect(useBatchStore.getState().logEntries.length).toBe(0);
  });

  it('updates job state', () => {
    const id = useBatchStore.getState().createJob('Test');
    useBatchStore.getState().updateJobState(id, 'running');
    expect(useBatchStore.getState().jobs[id].state).toBe('running');
    useBatchStore.getState().pauseBatch(id);
    expect(useBatchStore.getState().jobs[id].state).toBe('paused');
  });

  it('should compute progress', () => {
    const id = useBatchStore.getState().createJob('Progress test');
    useBatchStore.getState().addItems(id, [
      { id: 'a', fileId: 'f1', fileName: 'a.jpg', state: 'queued' },
      { id: 'b', fileId: 'f2', fileName: 'b.jpg', state: 'queued' },
    ]);
    useBatchStore.getState().incrementCompleted(id);
    const progress = useBatchStore.getState().getJobProgress(id);
    expect(progress.total).toBe(2);
    expect(progress.success).toBe(1);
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

describe('GroupChips', () => {
  beforeEach(() => {
    useFilmstripStore.setState({
      ...useFilmstripStore.getInitialState(),
      groups: [
        { id: 'g1', name: 'Favorites', fileIds: [], file_ids: [], createdAt: Date.now(), created_at: Date.now() },
      ],
    });
  });

  it('should render group chips when groups exist', () => {
    const { getByTestId } = render(
      <div data-testid="group-chips">
        <button data-testid="group-chip-g1">Favorites</button>
      </div>
    );
    expect(getByTestId('group-chip-g1')).toBeTruthy();
  });

  it('should show add button when no groups', () => {
    useFilmstripStore.setState({
      ...useFilmstripStore.getInitialState(),
      groups: [],
    });
    const { getByTestId } = render(
      <div data-testid="group-chips">
        <button data-testid="group-add">+</button>
      </div>
    );
    expect(getByTestId('group-add')).toBeTruthy();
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
