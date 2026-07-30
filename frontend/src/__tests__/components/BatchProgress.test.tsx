import { describe, it, expect, vi } from 'vitest';
import { render } from '@testing-library/react';
import { BatchProgress } from '../../components/batch/BatchProgress';
import { useBatchStore } from '../../stores/useBatchStore';

vi.mock('../../stores/useBatchStore', () => ({
  useBatchStore: vi.fn(),
}));

describe('BatchProgress', () => {
  it('renders progress section', () => {
    vi.mocked(useBatchStore).mockImplementation((selector: any) => selector({
      status: null, queue: [], isRunning: false, isPaused: false,
      startBatchV2: vi.fn(), pauseBatchV2: vi.fn(),
      resumeBatch: vi.fn(), cancelBatchV2: vi.fn(),
    }));
    const { getByTestId } = render(<BatchProgress />);
    expect(getByTestId('batch-progress')).toBeTruthy();
  });

  it('shows stats cards with testids', () => {
    vi.mocked(useBatchStore).mockImplementation((selector: any) => selector({
      status: { batch_id: 'b1', state: 'running', items: [], total: 10, done: 3,
               success: 2, failed: 0, elapsed_sec: 10, eta_sec: 20, stages: [] },
      queue: [], isRunning: true, isPaused: false,
      startBatchV2: vi.fn(), pauseBatchV2: vi.fn(),
      resumeBatch: vi.fn(), cancelBatchV2: vi.fn(),
    }));
    const { getByTestId } = render(<BatchProgress />);
    expect(getByTestId('batch-stat-completed')).toBeTruthy();
    expect(getByTestId('batch-stat-pending')).toBeTruthy();
  });

  it('shows pause button when running', () => {
    vi.mocked(useBatchStore).mockImplementation((selector: any) => selector({
      status: null, queue: [], isRunning: true, isPaused: false,
      startBatchV2: vi.fn(), pauseBatchV2: vi.fn(),
      resumeBatch: vi.fn(), cancelBatchV2: vi.fn(),
    }));
    const { getByTestId } = render(<BatchProgress />);
    expect(getByTestId('batch-pause')).toBeTruthy();
  });
});
