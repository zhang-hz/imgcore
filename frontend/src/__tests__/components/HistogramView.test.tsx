import { afterEach, describe, expect, it, vi } from 'vitest';
import { render, waitFor } from '@testing-library/react';
import { HistogramView } from '../../components/info/HistogramView';
import { filesApi } from '../../api/files';

vi.mock('../../api/files', () => ({
  filesApi: {
    histogram: vi.fn().mockImplementation(() => new Promise(() => {})), // default: never resolves
  },
}));

// 真实直方图数据（16 bins，各通道含非零计数——模拟后端 files_histogram
// 实装后的返回形状 {r,g,b,luminance,bins}）
const REAL_HISTOGRAM = {
  r: [5, 0, 0, 0, 3, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 2],
  g: [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16],
  b: [16, 15, 14, 13, 12, 11, 10, 9, 8, 7, 6, 5, 4, 3, 2, 1],
  luminance: [0, 1, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1],
  bins: 16,
};

describe('HistogramView', () => {
  afterEach(() => {
    vi.clearAllMocks();
    // 恢复默认"永不解约"行为，避免测试间状态泄漏
    vi.mocked(filesApi.histogram).mockImplementation(() => new Promise(() => {}));
  });

  it('shows loading skeleton while fetching', () => {
    const { getByTestId } = render(<HistogramView fileId="test-1" />);
    expect(getByTestId('histogram-loading')).toBeTruthy();
  });

  it('F06/F27：真实直方图数据成功分支——渲染 canvas（不再全零 stub）', async () => {
    vi.mocked(filesApi.histogram).mockResolvedValue(REAL_HISTOGRAM);
    const { getByTestId } = render(<HistogramView fileId="test-1" />);
    await waitFor(() => expect(getByTestId('histogram-view')).toBeTruthy());
    expect(getByTestId('histogram-canvas')).toBeTruthy();
    // 按当前选中文件请求（fileId 透传）
    expect(filesApi.histogram).toHaveBeenCalledWith('test-1');
  });

  it('请求失败显示错误分支', async () => {
    vi.mocked(filesApi.histogram).mockRejectedValue(new Error('decode_error'));
    const { getByTestId } = render(<HistogramView fileId="test-1" />);
    await waitFor(() => expect(getByTestId('histogram-error')).toBeTruthy());
  });
});
