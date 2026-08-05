import { describe, it, expect, vi, beforeEach } from 'vitest';
import { render, screen, act, waitFor } from '@testing-library/react';
import { FluentProvider, webLightTheme } from '@fluentui/react-components';
import { InfoPanel } from '../../components/info/InfoPanel';
import { useAppStore } from '../../stores/useAppStore';

const mockMetadata = vi.hoisted(() => vi.fn());

vi.mock('../../api/files', () => ({
  filesApi: {
    metadata: mockMetadata,
    select: vi.fn(),
    setRating: vi.fn(),
    setTags: vi.fn(),
  },
}));

// 其他子组件（ExifView/HistogramView/RatingEditor）mock 掉，聚焦 InfoPanel 自身逻辑
vi.mock('../../components/info/ExifView', () => ({ ExifView: () => <div data-testid="mock-exif" /> }));
vi.mock('../../components/info/HistogramView', () => ({ HistogramView: () => <div data-testid="mock-histogram" /> }));
vi.mock('../../components/info/RatingEditor', () => ({ RatingEditor: () => <div data-testid="mock-rating" /> }));

function withFluent(ui: React.ReactElement) {
  return render(<FluentProvider theme={webLightTheme}>{ui}</FluentProvider>);
}

const METADATA = {
  file_id: 'f1',
  path: '/tmp/photo.jpg',
  size: 100,
  mtime: 1000,
  image_info: { width: 100, height: 100, format: 'JPEG', bit_depth: 8, color_space: 'sRGB' },
  exif: {},
  tags: [],
};

describe('InfoPanel', () => {
  beforeEach(() => {
    mockMetadata.mockReset();
    useAppStore.setState({ selectedFileId: null });
  });

  it('显示空态：未选中文件', () => {
    withFluent(<InfoPanel />);
    expect(screen.getByText('Select an image to view details')).toBeInTheDocument();
  });

  it('F07/F31：预览图经 convertFileSrc(绝对路径) 加载，不再用 tauri:// 死协议', async () => {
    mockMetadata.mockResolvedValue(METADATA);
    useAppStore.setState({ selectedFileId: 'f1' });
    withFluent(<InfoPanel />);
    await waitFor(() => expect(mockMetadata).toHaveBeenCalledWith('f1'));
    const img = await screen.findByTestId('info-preview-img');
    // convertFileSrc 在测试环境（window.__TAURI_INTERNALS__ 缺失）返回原样路径——
    // 断言 src 包含文件绝对路径（而不是 tauri://localhost/ 死 URL）
    expect((img as HTMLImageElement).src).not.toContain('tauri://localhost');
    expect((img as HTMLImageElement).src).toContain('/tmp/photo.jpg');
  });

  it('F01：metadata 取消守卫——快切文件时旧响应不覆盖新选择', async () => {
    // 第一个请求延迟返回，第二个请求先返回；旧响应不得覆盖新文件数据
    let resolveFirst!: (v: unknown) => void;
    mockMetadata.mockImplementationOnce(() => new Promise((r) => { resolveFirst = r; }));
    mockMetadata.mockResolvedValue({ ...METADATA, file_id: 'f2', path: '/tmp/photo2.jpg' });

    useAppStore.setState({ selectedFileId: 'f1' });
    withFluent(<InfoPanel />);

    // 切换到 f2（旧请求仍在途）
    act(() => { useAppStore.setState({ selectedFileId: 'f2' }); });
    await waitFor(() => expect(mockMetadata).toHaveBeenCalledTimes(2));

    // 旧请求此刻才返回
    await act(async () => { resolveFirst({ ...METADATA, file_id: 'f1', path: '/tmp/old.jpg' }); });

    const img = await screen.findByTestId('info-preview-img');
    // 应显示新文件（f2）的预览图，而非被旧响应覆盖
    expect((img as HTMLImageElement).src).toContain('/tmp/photo2.jpg');
    expect((img as HTMLImageElement).src).not.toContain('/tmp/old.jpg');
  });
});
