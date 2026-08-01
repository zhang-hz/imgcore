import { describe, it, expect, vi, beforeEach } from 'vitest';
import { render, fireEvent } from '@testing-library/react';
import { BatchLog } from '../../components/batch/BatchLog';
import { useLogStore } from '../../stores/useLogStore';

vi.mock('../../stores/useLogStore', () => ({
  useLogStore: vi.fn(),
}));

const mockLogs = (logs: any[]) => {
  vi.mocked(useLogStore).mockImplementation((selector: any) => selector({ logs }));
};

describe('BatchLog', () => {
  beforeEach(() => {
    vi.clearAllMocks();
  });

  it('keeps batch-log wrapper and renders LogView empty state', () => {
    mockLogs([]);
    const { getByTestId, getByText } = render(<BatchLog />);
    expect(getByTestId('batch-log')).toBeTruthy();
    expect(getByTestId('log-view')).toBeTruthy();
    expect(getByText('No log entries yet')).toBeTruthy();
  });

  it('renders log entries through LogView', () => {
    mockLogs([
      { ts: 1000, source: 'frontend', level: 'info', code: 'invoke_ok', message: 'Info message' },
      { ts: 2000, source: 'backend', level: 'error', code: 'decode_error', message: 'Error message' },
    ]);
    const { getAllByTestId } = render(<BatchLog />);
    const rows = getAllByTestId('log-entry');
    expect(rows).toHaveLength(2);
    expect(rows[0].getAttribute('data-level')).toBe('info');
    expect(rows[1].getAttribute('data-source')).toBe('backend');
  });

  it('filters logs by level', () => {
    mockLogs([
      { ts: 1000, source: 'frontend', level: 'info', code: 'invoke_ok', message: 'Info message' },
      { ts: 2000, source: 'backend', level: 'error', code: 'decode_error', message: 'Error message' },
    ]);
    const { getByTestId, queryByText } = render(<BatchLog />);
    const filter = getByTestId('log-level-filter') as HTMLSelectElement;
    fireEvent.change(filter, { target: { value: 'error' } });
    expect(queryByText(/Info message/)).toBeNull();
    expect(queryByText(/Error message/)).toBeTruthy();
  });

  it('renders source filter', () => {
    mockLogs([]);
    const { getByTestId } = render(<BatchLog />);
    expect(getByTestId('log-source-filter')).toBeTruthy();
  });
});
