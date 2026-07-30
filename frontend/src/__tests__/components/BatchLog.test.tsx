import { describe, it, expect, vi } from 'vitest';
import { render, fireEvent } from '@testing-library/react';
import { BatchLog } from '../../components/batch/BatchLog';
import { useBatchStore } from '../../stores/useBatchStore';

vi.mock('../../stores/useBatchStore', () => ({
  useBatchStore: vi.fn(),
}));

describe('BatchLog', () => {
  beforeEach(() => {
    vi.clearAllMocks();
  });

  it('renders empty state', () => {
    vi.mocked(useBatchStore).mockImplementation((selector: any) => selector({ logs: [] }));
    const { getByText } = render(<BatchLog />);
    expect(getByText('No log entries yet')).toBeTruthy();
  });

  it('renders log entries', () => {
    vi.mocked(useBatchStore).mockImplementation((selector: any) => selector({
      logs: [
        { timestamp: 1000, level: 'info', message: 'Info message' },
        { timestamp: 2000, level: 'error', message: 'Error message' },
      ],
    }));
    const { getByText } = render(<BatchLog />);
    expect(getByText('Info message')).toBeTruthy();
    expect(getByText('Error message')).toBeTruthy();
  });

  it('filters logs by level', () => {
    vi.mocked(useBatchStore).mockImplementation((selector: any) => selector({
      logs: [
        { timestamp: 1000, level: 'info', message: 'Info message' },
        { timestamp: 2000, level: 'error', message: 'Error message' },
      ],
    }));
    const { getByTestId, queryByText } = render(<BatchLog />);
    const filter = getByTestId('log-level-filter') as HTMLSelectElement;
    fireEvent.change(filter, { target: { value: 'error' } });
    expect(queryByText('Info message')).toBeNull();
    expect(queryByText('Error message')).toBeTruthy();
  });
});
