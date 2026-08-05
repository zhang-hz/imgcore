import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest';
import { render, fireEvent } from '@testing-library/react';
import { FilterBar } from '../../components/filmstrip/FilterBar';

// 审计 F28：旧 mock 把 setFilter 等写死在工厂内无法断言；改用 hoisted 对象，
// 使测试能校验输入框 value 回显 store filterText、以及防抖后的 setFilter 接线。
const mockFilmstrip = vi.hoisted(() => ({
  filterText: 'test',
  filterType: 'all',
  setFilter: vi.fn(),
  setFilterType: vi.fn(),
}));

vi.mock('../../stores/useFilmstripStore', () => ({
  useFilmstripStore: (selector: any) => selector(mockFilmstrip),
}));

describe('FilterBar', () => {
  beforeEach(() => {
    mockFilmstrip.setFilter.mockClear();
    mockFilmstrip.setFilterType.mockClear();
  });

  afterEach(() => {
    vi.useRealTimers();
  });

  it('renders search input', () => {
    const { getByTestId } = render(<FilterBar />);
    expect(getByTestId('filter-search')).toBeTruthy();
  });

  it('shows current filterText value', () => {
    // 审计 F28：旧断言恒真（与上一用例相同）——现在校验输入框 value
    // 回显 store 的 filterText（本地受控状态初值来自 store）
    const { getByTestId } = render(<FilterBar />);
    const input = getByTestId('filter-search') as HTMLInputElement;
    expect(input.value).toBe('test');
  });

  it('renders type filter dropdown', () => {
    const { getByTestId } = render(<FilterBar />);
    expect(getByTestId('filter-type-select')).toBeTruthy();
  });

  it('输入后经 300ms 防抖调用 setFilter（store 接线，审计 F28）', () => {
    vi.useFakeTimers();
    const { getByTestId } = render(<FilterBar />);
    const input = getByTestId('filter-search') as HTMLInputElement;

    fireEvent.change(input, { target: { value: 'raw' } });
    // 本地状态立即回显，store 调用被防抖
    expect(input.value).toBe('raw');
    expect(mockFilmstrip.setFilter).not.toHaveBeenCalled();

    vi.advanceTimersByTime(299);
    expect(mockFilmstrip.setFilter).not.toHaveBeenCalled();

    vi.advanceTimersByTime(1);
    expect(mockFilmstrip.setFilter).toHaveBeenCalledWith('raw');
  });

  it('select 变更调用 setFilterType', () => {
    const { getByTestId } = render(<FilterBar />);
    fireEvent.change(getByTestId('filter-type-select'), { target: { value: 'raw' } });
    expect(mockFilmstrip.setFilterType).toHaveBeenCalledWith('raw');
  });
});
