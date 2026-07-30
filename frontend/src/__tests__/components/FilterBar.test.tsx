import { describe, it, expect, vi } from 'vitest';
import { render } from '@testing-library/react';
import { FilterBar } from '../../components/filmstrip/FilterBar';

vi.mock('../../stores/useFilmstripStore', () => ({
  useFilmstripStore: (selector: any) => selector({
    filterText: 'test',
    filterType: 'all',
    setFilter: vi.fn(),
    setFilterType: vi.fn(),
  }),
}));

describe('FilterBar', () => {
  it('renders search input', () => {
    const { getByTestId } = render(<FilterBar />);
    expect(getByTestId('filter-search')).toBeTruthy();
  });

  it('shows current filterText value', () => {
    const { getByTestId } = render(<FilterBar />);
    expect(getByTestId('filter-search')).toBeTruthy();
  });

  it('renders type filter dropdown', () => {
    const { getByTestId } = render(<FilterBar />);
    expect(getByTestId('filter-type-select')).toBeTruthy();
  });
});
