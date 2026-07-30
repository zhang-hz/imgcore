import { describe, it, expect, vi } from 'vitest';
import { render } from '@testing-library/react';
import { BatchQueue } from '../../components/batch/BatchQueue';
import { useBatchStore } from '../../stores/useBatchStore';

vi.mock('../../stores/useBatchStore', () => ({
  useBatchStore: vi.fn(),
}));

describe('BatchQueue', () => {
  it('renders empty state when no items', () => {
    vi.mocked(useBatchStore).mockImplementation((selector: any) => selector({
      queue: [], isLoading: false,
    }));
    const { getByTestId } = render(<BatchQueue />);
    expect(getByTestId('batch-queue-empty')).toBeTruthy();
  });

  it('renders loading state', () => {
    vi.mocked(useBatchStore).mockImplementation((selector: any) => selector({
      queue: [], isLoading: true,
    }));
    const { getByTestId } = render(<BatchQueue />);
    expect(getByTestId('batch-queue-loading')).toBeTruthy();
  });

  it('renders error state', () => {
    vi.mocked(useBatchStore).mockImplementation((selector: any) => selector({
      queue: [], isLoading: false, error: 'Failed to load',
    }));
    const { getByTestId } = render(<BatchQueue />);
    expect(getByTestId('batch-queue-error')).toBeTruthy();
  });
});
