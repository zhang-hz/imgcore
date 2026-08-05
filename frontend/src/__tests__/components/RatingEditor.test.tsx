import { describe, it, expect, vi, beforeEach } from 'vitest';
import { render, screen, fireEvent, act } from '@testing-library/react';
import { RatingEditor } from '../../components/info/RatingEditor';
import { filesApi } from '../../api/files';

vi.mock('../../api/files', () => ({
  filesApi: {
    setRating: vi.fn(),
  },
}));

const mockedSetRating = vi.mocked(filesApi.setRating);

describe('RatingEditor（审计 F04/F05）', () => {
  beforeEach(() => {
    mockedSetRating.mockReset();
    mockedSetRating.mockResolvedValue(undefined);
  });

  it('星级点击调用 setRating 且失败时报错并回滚', async () => {
    const error = vi.spyOn(console, 'error').mockImplementation(() => {});
    mockedSetRating.mockRejectedValueOnce(new Error('backend down'));
    render(<RatingEditor fileId="f1" currentRating={0} />);

    fireEvent.click(screen.getByTestId('rating-star-1'));
    await act(async () => {});

    expect(mockedSetRating).toHaveBeenCalledWith('f1', 1);
    expect(error).toHaveBeenCalled();
    // 失败回滚：UI 回到 props 值（0 颗星），避免与后端状态分歧
    expect(screen.getByTestId('rating-star-1')).toHaveAttribute('data-active', 'false');
    error.mockRestore();
  });

  it('星级点击成功后高亮并持久化', async () => {
    render(<RatingEditor fileId="f1" currentRating={0} />);
    fireEvent.click(screen.getByTestId('rating-star-3'));
    expect(mockedSetRating).toHaveBeenCalledWith('f1', 3);
    expect(screen.getByTestId('rating-star-1')).toHaveAttribute('data-active', 'true');
    expect(screen.getByTestId('rating-star-3')).toHaveAttribute('data-active', 'true');
    expect(screen.getByTestId('rating-star-4')).toHaveAttribute('data-active', 'false');
  });

  it('色标点击更新本地高亮并调用 setRating', () => {
    render(<RatingEditor fileId="f1" currentRating={0} colorLabel={undefined} />);
    const red = screen.getByTestId('rating-color-red');
    expect(red).toHaveAttribute('data-active', 'false');

    fireEvent.click(red);
    expect(mockedSetRating).toHaveBeenCalledWith('f1', undefined, 'red');
    expect(screen.getByTestId('rating-color-red')).toHaveAttribute('data-active', 'true');

    // 再次点击已选色标 = 清除
    fireEvent.click(red);
    expect(mockedSetRating).toHaveBeenLastCalledWith('f1', undefined, null);
    expect(screen.getByTestId('rating-color-red')).toHaveAttribute('data-active', 'false');
    // audit high#1：色标路径不再携带 rating（undefined），清除显式传 null
  });

  it('色标请求失败时报错并回滚高亮', async () => {
    const error = vi.spyOn(console, 'error').mockImplementation(() => {});
    mockedSetRating.mockRejectedValueOnce(new Error('backend down'));
    render(<RatingEditor fileId="f1" currentRating={0} colorLabel={undefined} />);

    fireEvent.click(screen.getByTestId('rating-color-green'));
    await act(async () => {});

    expect(error).toHaveBeenCalled();
    expect(screen.getByTestId('rating-color-green')).toHaveAttribute('data-active', 'false');
    error.mockRestore();
  });

  it('文件切换（props 变化）时星级与色标状态同步重置', () => {
    const { rerender } = render(
      <RatingEditor fileId="f1" currentRating={3} colorLabel="blue" />,
    );
    expect(screen.getByTestId('rating-star-3')).toHaveAttribute('data-active', 'true');
    expect(screen.getByTestId('rating-color-blue')).toHaveAttribute('data-active', 'true');

    // 切换到另一文件：props 变化 → 本地状态重置
    rerender(<RatingEditor fileId="f2" currentRating={1} colorLabel="red" />);
    expect(screen.getByTestId('rating-star-1')).toHaveAttribute('data-active', 'true');
    expect(screen.getByTestId('rating-star-3')).toHaveAttribute('data-active', 'false');
    expect(screen.getByTestId('rating-color-red')).toHaveAttribute('data-active', 'true');
    expect(screen.getByTestId('rating-color-blue')).toHaveAttribute('data-active', 'false');
  });
});
