import { describe, it, expect, beforeEach } from 'vitest';
import { useAppStore } from '../stores/useAppStore';
import { useFilmstripStore } from '../stores/useFilmstripStore';
import { usePipelineStore } from '../stores/usePipelineStore';
import { useSettingsStore } from '../stores/useSettingsStore';
import { useOverrideStore } from '../stores/useOverrideStore';
import { useBatchStore } from '../stores/useBatchStore';

describe('useAppStore', () => {
  beforeEach(() => {
    useAppStore.setState({ mode: 'edit', library: [], activeFileId: null, isDirty: false });
  });

  it('should toggle mode', () => {
    expect(useAppStore.getState().mode).toBe('edit');
    useAppStore.getState().toggleMode();
    expect(useAppStore.getState().mode).toBe('batch');
    useAppStore.getState().toggleMode();
    expect(useAppStore.getState().mode).toBe('edit');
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

  it('should clear pipeline', () => {
    usePipelineStore.getState().addNode({
      id: '', opId: 'exposure', x: 0, y: 0, params: {}, enabled: true,
    });
    usePipelineStore.getState().clearPipeline();
    expect(usePipelineStore.getState().nodes.length).toBe(0);
    expect(usePipelineStore.getState().edges.length).toBe(0);
    expect(usePipelineStore.getState().selectedNodeId).toBeNull();
    expect(usePipelineStore.getState().isDirty).toBe(false);
  });

  it('should update node params', () => {
    const id = usePipelineStore.getState().addNode({
      id: '', opId: 'exposure', x: 0, y: 0, params: { exposure: 1.0 }, enabled: true,
    });
    usePipelineStore.getState().updateNodeParams(id, { exposure: 2.0 });
    const node = usePipelineStore.getState().nodes.find((n) => n.id === id);
    expect(node?.data.params.exposure).toBe(2.0);
  });
});

describe('useSettingsStore', () => {
  beforeEach(() => {
    useSettingsStore.getState().resetSettings();
  });

  it('should update settings', () => {
    useSettingsStore.getState().setSettings({ smartDebounceMs: 200 });
    expect(useSettingsStore.getState().settings.smartDebounceMs).toBe(200);
  });

  it('should reset settings to defaults', () => {
    useSettingsStore.getState().setSettings({ smartDebounceMs: 999 });
    useSettingsStore.getState().resetSettings();
    expect(useSettingsStore.getState().settings.smartDebounceMs).toBe(100);
  });

  it('should update multiple settings at once', () => {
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

  it('should update item state', () => {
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

  it('should update job state', () => {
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
