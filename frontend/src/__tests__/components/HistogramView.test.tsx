import { describe, it, expect, vi } from 'vitest';
import { render } from '@testing-library/react';
import { HistogramView } from '../../components/info/HistogramView';

vi.mock('../../api/files', () => ({
  filesApi: {
    histogram: vi.fn().mockImplementation(() => new Promise(() => {})), // never resolves
  },
}));

describe('HistogramView', () => {
  it('shows loading skeleton while fetching', () => {
    const { getByTestId } = render(<HistogramView fileId="test-1" />);
    expect(getByTestId('histogram-loading')).toBeTruthy();
  });
});
