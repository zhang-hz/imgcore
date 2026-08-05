import { describe, it, expect, vi, beforeEach } from 'vitest';
import { render, screen, fireEvent, waitFor } from '@testing-library/react';
import { FluentProvider, webLightTheme } from '@fluentui/react-components';
import { ImageList } from '../../components/filmstrip/ImageList';
import { useAppStore } from '../../stores/useAppStore';
import { useFilmstripStore, MAX_THUMBNAIL_AUTO_RETRIES } from '../../stores/useFilmstripStore';
import { filesApi } from '../../api/files';

vi.mock('../../components/filmstrip/ImageCard', () => ({
  ImageCard: ({ file }: { file: { path: string } }) => (
    <div data-testid="mock-card" data-path={file.path} />
  ),
}));

vi.mock('../../api/files', () => ({
  filesApi: {
    list: vi.fn(),
    thumbnails: vi.fn().mockResolvedValue([]),
  },
}));

describe('ImageList 断连重试（审计 F02）', () => {
  beforeEach(() => {
    useAppStore.setState(useAppStore.getInitialState());
    useFilmstripStore.setState(useFilmstripStore.getInitialState());
  });

  it('Retry 按钮 ping 成功后触发 loadFiles，图库不再永久空白', async () => {
    const pingBackend = vi.fn(async () => {
      // 模拟真实 pingBackend 的连接状态更新（store 内 set backendStatus）
      useAppStore.setState({ backendStatus: 'connected' });
    });
    const loadFiles = vi.fn().mockResolvedValue(undefined);
    useAppStore.setState({
      backendStatus: 'disconnected',
      files: [],
      pingBackend,
      loadFiles,
    });

    render(
      <FluentProvider theme={webLightTheme}>
        <ImageList />
      </FluentProvider>
    );

    expect(screen.getByTestId('filmstrip-error')).toBeDefined();
    fireEvent.click(screen.getByTestId('filmstrip-retry'));

    // 先 ping 确认连通，再 loadFiles（旧实现只 ping——图库永久空白）
    await waitFor(() => expect(pingBackend).toHaveBeenCalled());
    await waitFor(() => expect(loadFiles).toHaveBeenCalled());
    expect(pingBackend).toHaveBeenCalledTimes(1);
    expect(loadFiles).toHaveBeenCalledTimes(1);
  });

  it('ping 失败时不触发 loadFiles（连接未恢复）', async () => {
    const pingBackend = vi.fn(async () => {
      useAppStore.setState({ backendStatus: 'disconnected' });
    });
    const loadFiles = vi.fn().mockResolvedValue(undefined);
    useAppStore.setState({
      backendStatus: 'disconnected',
      files: [],
      pingBackend,
      loadFiles,
    });

    render(
      <FluentProvider theme={webLightTheme}>
        <ImageList />
      </FluentProvider>
    );

    fireEvent.click(screen.getByTestId('filmstrip-retry'));
    await waitFor(() => expect(pingBackend).toHaveBeenCalled());
    await new Promise((r) => setTimeout(r, 10));
    expect(loadFiles).not.toHaveBeenCalled();
  });
});

describe('ImageList Type 排序（审计 F03）', () => {
  beforeEach(() => {
    useAppStore.setState(useAppStore.getInitialState());
    useFilmstripStore.setState(useFilmstripStore.getInitialState());
  });

  it('SortBar 的 Type 选项有对应 case：按扩展名排序', () => {
    useAppStore.setState({
      backendStatus: 'connected',
      files: [
        { id: 'c', path: '/x/scan.png', name: 'scan.png', size: 1, mtime: 1 },
        { id: 'a', path: '/x/photo.jpg', name: 'photo.jpg', size: 1, mtime: 1 },
        { id: 'b', path: '/x/raw.arw', name: 'raw.arw', size: 1, mtime: 1 },
      ],
      selectedFileIds: new Set(),
    });
    useFilmstripStore.setState({ sortBy: 'type', sortOrder: 'asc', thumbnailEntries: new Map() });

    render(
      <FluentProvider theme={webLightTheme}>
        <ImageList />
      </FluentProvider>
    );

    const paths = screen.getAllByTestId('mock-card').map((c) => c.getAttribute('data-path'));
    // arw < jpg < png（扩展名升序）
    expect(paths).toEqual(['/x/raw.arw', '/x/photo.jpg', '/x/scan.png']);
  });

  it('Type 排序支持降序', () => {
    useAppStore.setState({
      backendStatus: 'connected',
      files: [
        { id: 'c', path: '/x/scan.png', name: 'scan.png', size: 1, mtime: 1 },
        { id: 'a', path: '/x/photo.jpg', name: 'photo.jpg', size: 1, mtime: 1 },
      ],
      selectedFileIds: new Set(),
    });
    useFilmstripStore.setState({ sortBy: 'type', sortOrder: 'desc', thumbnailEntries: new Map() });

    render(
      <FluentProvider theme={webLightTheme}>
        <ImageList />
      </FluentProvider>
    );

    const paths = screen.getAllByTestId('mock-card').map((c) => c.getAttribute('data-path'));
    expect(paths).toEqual(['/x/scan.png', '/x/photo.jpg']);
  });
});

describe('ImageList 定时重试风暴（审计 F24）', () => {
  beforeEach(() => {
    useAppStore.setState(useAppStore.getInitialState());
    useFilmstripStore.setState(useFilmstripStore.getInitialState());
    vi.clearAllMocks();
    // 默认：所有缩略图请求失败（items 为空 → 逐条失败）
    vi.mocked(filesApi.thumbnails).mockResolvedValue([]);
  });

  it('30s 重试仅限可见区，连续失败达上限后停止自动重试', async () => {
    vi.useFakeTimers();
    try {
      useAppStore.setState({
        backendStatus: 'connected',
        files: Array.from({ length: 10 }, (_, i) => ({
          id: `f${i}`,
          path: `/x/img${i}.jpg`,
          name: `img${i}.jpg`,
          size: 1,
          mtime: 1,
        })),
        selectedFileIds: new Set(),
      });

      render(
        <FluentProvider theme={webLightTheme}>
          <ImageList />
        </FluentProvider>
      );

      // 挂载即拉取可见区（jsdom clientHeight=0 → 前 5 条），不拉全库
      expect(filesApi.thumbnails).toHaveBeenCalledTimes(1);
      const firstIds = vi.mocked(filesApi.thumbnails).mock.calls[0][0] as string[];
      expect(firstIds.length).toBeLessThanOrEqual(5);
      expect(
        firstIds.every((id) => Number(id.slice(1)) < 5),
        `仅可见区被请求: ${firstIds.join(',')}`,
      ).toBe(true);

      // 每 30s 一次重试（失败计数 1→2→3），达到上限（3）后不再自动重试
      await vi.advanceTimersByTimeAsync(30000);
      await vi.advanceTimersByTimeAsync(30000);
      expect(vi.mocked(filesApi.thumbnails).mock.calls.length).toBe(3);

      // 再走 4 个周期：仍停留在 3 次（RAW 等永不成功格式不再无限风暴）
      await vi.advanceTimersByTimeAsync(120000);
      expect(vi.mocked(filesApi.thumbnails).mock.calls.length).toBe(3);
      // 每次请求都只含可见区 id
      for (const call of vi.mocked(filesApi.thumbnails).mock.calls) {
        const ids = call[0] as string[];
        expect(ids.every((id) => Number(id.slice(1)) < 5)).toBe(true);
      }
    } finally {
      vi.useRealTimers();
    }
  });

  it('退避计数与常量一致（防御：上限被误改时测试同步失败）', () => {
    expect(MAX_THUMBNAIL_AUTO_RETRIES).toBe(3);
  });
});
