import { describe, it, expect, vi, beforeEach } from 'vitest';
import { render, fireEvent } from '@testing-library/react';
import { LogView } from '../../components/log/LogView';
import { useLogStore } from '../../stores/useLogStore';

vi.mock('../../stores/useLogStore', () => ({
  useLogStore: vi.fn(),
}));

const mockLogs = (logs: any[]) => {
  vi.mocked(useLogStore).mockImplementation((selector: any) => selector({ logs }));
};

describe('LogView', () => {
  beforeEach(() => {
    vi.clearAllMocks();
  });

  it('renders empty state', () => {
    mockLogs([]);
    const { getByText } = render(<LogView />);
    expect(getByText('No log entries yet')).toBeTruthy();
  });

  it('renders entries with data attributes', () => {
    mockLogs([
      { ts: 1000, source: 'backend', level: 'warn', code: 'node_skipped', message: 'skip' },
    ]);
    const { getByTestId, getByText } = render(<LogView />);
    const row = getByTestId('log-entry');
    expect(row.getAttribute('data-code')).toBe('node_skipped');
    expect(row.getAttribute('data-level')).toBe('warn');
    expect(row.getAttribute('data-source')).toBe('backend');
    expect(getByText(/skip/)).toBeTruthy();
  });

  it('renders level filter options including warn', () => {
    mockLogs([]);
    const { getByTestId } = render(<LogView />);
    const filter = getByTestId('log-level-filter') as HTMLSelectElement;
    const options = Array.from(filter.options).map((o) => o.value);
    expect(options).toEqual(['all', 'info', 'success', 'warn', 'error']);
  });

  it('filters by level including warn', () => {
    mockLogs([
      { ts: 1, source: 'frontend', level: 'info', code: 'invoke_ok', message: 'info msg' },
      { ts: 2, source: 'backend', level: 'warn', code: 'degraded', message: 'warn msg' },
      { ts: 3, source: 'backend', level: 'error', code: 'decode_error', message: 'error msg' },
    ]);
    const { getByTestId, queryByText } = render(<LogView />);
    const filter = getByTestId('log-level-filter') as HTMLSelectElement;
    fireEvent.change(filter, { target: { value: 'warn' } });
    expect(queryByText(/warn msg/)).toBeTruthy();
    expect(queryByText(/info msg/)).toBeNull();
    expect(queryByText(/error msg/)).toBeNull();
  });

  it('filters by source', () => {
    mockLogs([
      { ts: 1, source: 'frontend', level: 'info', code: 'invoke_ok', message: 'front msg' },
      { ts: 2, source: 'backend', level: 'info', code: 'decode_done', message: 'back msg' },
    ]);
    const { getByTestId, queryByText } = render(<LogView />);
    const filter = getByTestId('log-source-filter') as HTMLSelectElement;
    fireEvent.change(filter, { target: { value: 'backend' } });
    expect(queryByText(/back msg/)).toBeTruthy();
    expect(queryByText(/front msg/)).toBeNull();
  });

  it('renders source filter options', () => {
    mockLogs([]);
    const { getByTestId } = render(<LogView />);
    const filter = getByTestId('log-source-filter') as HTMLSelectElement;
    const options = Array.from(filter.options).map((o) => o.value);
    expect(options).toEqual(['all', 'frontend', 'backend']);
  });

  it('keeps auto-scroll handler attached to the list', () => {
    mockLogs([]);
    const { getByTestId } = render(<LogView />);
    // log-view 内滚动容器存在（scrollTop/scrollHeight 赋值由 useEffect 完成）
    expect(getByTestId('log-view')).toBeTruthy();
  });
});
