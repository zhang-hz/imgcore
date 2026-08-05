import { describe, it, expect, vi, beforeEach } from 'vitest';
import { render, screen } from '@testing-library/react';
import { FluentProvider, webLightTheme } from '@fluentui/react-components';
import { GalleryGrid } from '../../components/gallery/GalleryGrid';
import { useAppStore } from '../../stores/useAppStore';

vi.mock('../../components/gallery/GalleryCard', () => ({
  GalleryCard: () => <div data-testid="mock-gallery-card" />,
}));

function withFluent(ui: React.ReactElement) {
  return render(<FluentProvider theme={webLightTheme}>{ui}</FluentProvider>);
}

describe('GalleryGrid ResizeObserver（审计 F01）', () => {
  beforeEach(() => {
    useAppStore.setState(useAppStore.getInitialState());
  });

  it('空库挂载后首次非空时建立 observer 并重算列数（不再冻结为 4）', async () => {
    // 先空库挂载：observer effect 早退（容器未挂载）
    const { rerender } = withFluent(<GalleryGrid />);
    expect(screen.getByText('Import images to get started')).toBeInTheDocument();

    // 文件到达后容器挂载，effect（依赖 files.length）重跑并 attach observer
    useAppStore.setState({
      files: [
        { id: 'a', path: '/a/1.jpg', name: '1.jpg', size: 1, mtime: 1 },
        { id: 'b', path: '/a/2.jpg', name: '2.jpg', size: 1, mtime: 1 },
      ],
    });
    rerender(
      <FluentProvider theme={webLightTheme}>
        <GalleryGrid />
      </FluentProvider>
    );

    // jsdom 下 clientWidth 为 0 → calcColumnCount(0) 返回 2（而非初始冻结值 4）
    const gridEl = screen.getByTestId('gallery-grid').firstChild as HTMLElement | null;
    expect(gridEl).not.toBeNull();
    expect(gridEl!.style.gridTemplateColumns).toBe('repeat(2, 1fr)');
    // 卡片渲染
    expect(screen.getAllByTestId('mock-gallery-card')).toHaveLength(2);
  });
});
