import { describe, it, expect, beforeEach, vi } from 'vitest';
import { render, screen, fireEvent, act } from '@testing-library/react';
import { FluentProvider, webLightTheme } from '@fluentui/react-components';
import { FilmstripToolbar } from '../../components/filmstrip/FilmstripToolbar';
import { FilmstripEmptyState } from '../../components/filmstrip/EmptyState';
import { useAppStore } from '../../stores/useAppStore';
import { useFilmstripStore } from '../../stores/useFilmstripStore';

// F05/F09 回归：files_open_dialog 返回新增条目 id 列表（后端已入库并持久化），
// 前端不得把返回值当路径再调 filesApi.add（会把 UUID 当路径制造幻影条目）——
// 改为 openDialog 后直接 loadFiles() 刷新列表。

const mockFilesApi = vi.hoisted(() => ({
  list: vi.fn(),
  add: vi.fn(),
  openDialog: vi.fn(),
  select: vi.fn(),
  remove: vi.fn(),
}));

const mockGroupsApi = vi.hoisted(() => ({
  list: vi.fn(),
}));

vi.mock('../../api/files', () => ({ filesApi: mockFilesApi }));
vi.mock('../../api/groups', () => ({ groupsApi: mockGroupsApi }));

function withFluent(ui: React.ReactElement) {
  return render(<FluentProvider theme={webLightTheme}>{ui}</FluentProvider>);
}

describe('导入流程（FilmstripToolbar）', () => {
  beforeEach(() => {
    vi.clearAllMocks();
    useAppStore.setState({
      files: [],
      library: [],
      selectedFileIds: new Set(),
      selectedFileId: null,
    });
    mockFilesApi.list.mockResolvedValue([]);
    mockGroupsApi.list.mockResolvedValue([]);
  });

  it('openDialog 返回 id 列表后触发 loadFiles 刷新，不再回灌 files_add', async () => {
    mockFilesApi.openDialog.mockResolvedValue(['uuid-1', 'uuid-2']);
    mockFilesApi.list.mockResolvedValue([
      { id: 'uuid-1', path: '/tmp/a.jpg', name: 'a.jpg', size: 1, mtime: 1 },
    ]);

    withFluent(<FilmstripToolbar />);
    fireEvent.click(screen.getByTestId('toolbar-import'));

    // 等待 handleImport 的异步副作用完成（openDialog → loadFiles）
    await vi.waitFor(() => expect(mockFilesApi.list).toHaveBeenCalled());

    expect(mockFilesApi.openDialog).toHaveBeenCalledWith(true);
    // 核心断言：不再把 id 列表当路径二次导入
    expect(mockFilesApi.add).not.toHaveBeenCalled();
    expect(mockFilesApi.list).toHaveBeenCalledTimes(1);
  });

  it('用户取消（空列表）时不触发任何刷新', async () => {
    mockFilesApi.openDialog.mockResolvedValue([]);

    withFluent(<FilmstripToolbar />);
    fireEvent.click(screen.getByTestId('toolbar-import'));
    await vi.waitFor(() => expect(mockFilesApi.openDialog).toHaveBeenCalled());

    expect(mockFilesApi.add).not.toHaveBeenCalled();
    expect(mockFilesApi.list).not.toHaveBeenCalled();
  });

  it('F03：导入期间 importing=true 驱动按钮禁用，完成/失败后复位', async () => {
    let resolveDialog!: (v: string[]) => void;
    mockFilesApi.openDialog.mockImplementationOnce(() => new Promise((r) => { resolveDialog = r; }));

    withFluent(<FilmstripToolbar />);
    const btn = screen.getByTestId('toolbar-import') as HTMLButtonElement;
    expect(btn.disabled).toBe(false);

    fireEvent.click(btn);
    // openDialog 在途 → importing=true → 按钮禁用（旧实现 _setImporting 从未调用）
    expect(btn.disabled).toBe(true);

    await act(async () => { resolveDialog(['uuid-1']); });
    await vi.waitFor(() => expect(btn.disabled).toBe(false));
    // 失败路径同样复位
    mockFilesApi.openDialog.mockRejectedValueOnce(new Error('dialog error'));
    fireEvent.click(btn);
    expect(btn.disabled).toBe(true);
    await vi.waitFor(() => expect(btn.disabled).toBe(false));
  });

  it('F03：Sort 按钮切换方向（升序↔降序），不再恒重置为升序', () => {
    useFilmstripStore.setState({ sortBy: 'name', sortOrder: 'asc' });
    withFluent(<FilmstripToolbar />);
    fireEvent.click(screen.getByText('Sort ▾'));
    expect(useFilmstripStore.getState().sortOrder).toBe('desc');
    fireEvent.click(screen.getByText('Sort ▾'));
    expect(useFilmstripStore.getState().sortOrder).toBe('asc');
  });
});

describe('导入流程（FilmstripEmptyState）', () => {
  beforeEach(() => {
    vi.clearAllMocks();
    mockFilesApi.list.mockResolvedValue([]);
    mockGroupsApi.list.mockResolvedValue([]);
  });

  it('openDialog 返回 id 列表后触发 loadFiles 刷新，不再回灌 files_add', async () => {
    mockFilesApi.openDialog.mockResolvedValue(['uuid-9']);

    withFluent(<FilmstripEmptyState />);
    fireEvent.click(screen.getByText('Import Images'));

    await vi.waitFor(() => expect(mockFilesApi.list).toHaveBeenCalled());

    expect(mockFilesApi.openDialog).toHaveBeenCalledWith(true);
    expect(mockFilesApi.add).not.toHaveBeenCalled();
    expect(mockFilesApi.list).toHaveBeenCalledTimes(1);
  });
});
