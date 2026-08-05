import { describe, it, expect, beforeEach } from 'vitest';
import { render, screen, act } from '@testing-library/react';
import { FluentProvider, webLightTheme } from '@fluentui/react-components';
import { StatusBar } from '../../components/layout/StatusBar';
import { useAppStore } from '../../stores/useAppStore';
import { useBatchStore } from '../../stores/useBatchStore';

function withFluent(ui: React.ReactElement) {
  return render(<FluentProvider theme={webLightTheme}>{ui}</FluentProvider>);
}

describe('StatusBar（审计 F31：真实数据）', () => {
  beforeEach(() => {
    useAppStore.setState(useAppStore.getInitialState());
    useBatchStore.setState(useBatchStore.getInitialState());
  });

  it('Develop 模式显示当前图像元数据的色彩空间/位深', () => {
    useAppStore.setState({
      mode: 'develop',
      activeFileId: 'f1',
      files: [{
        id: 'f1', path: '/a/1.jpg', name: '1.jpg', size: 1, mtime: 1,
        image_info: { width: 10, height: 10, format: 'JPEG', bit_depth: 16, color_space: 'AdobeRGB' },
      }],
    });
    withFluent(<StatusBar />);
    expect(screen.getByTestId('status-color-space').textContent).toBe('AdobeRGB');
    expect(screen.getByTestId('status-bit-depth').textContent).toBe('16-bit');
  });

  it('无图像元数据时色彩空间/位深显示 —（不再硬编码 sRGB/32-bit）', () => {
    useAppStore.setState({ mode: 'develop', activeFileId: 'f1', files: [] });
    withFluent(<StatusBar />);
    expect(screen.getByTestId('status-color-space').textContent).toBe('—');
    expect(screen.getByTestId('status-bit-depth').textContent).toBe('—');
  });

  it('Develop 模式显示预览缩放比（imgcore:preview-zoom 事件驱动）', () => {
    useAppStore.setState({ mode: 'develop', activeFileId: null, files: [] });
    withFluent(<StatusBar />);
    // 初始无缩放事件 → 不显示
    expect(screen.queryByTestId('status-zoom')).toBeNull();
    act(() => {
      window.dispatchEvent(new CustomEvent('imgcore:preview-zoom', { detail: { zoom: 1.5 } }));
    });
    expect(screen.getByTestId('status-zoom').textContent).toBe('150%');
  });

  it('Batch 模式显示队列数', () => {
    useAppStore.setState({ mode: 'batch' });
    useBatchStore.setState({ queue: [
      { file_id: 'a', file_name: 'a', status: 'processing', progress: 0 },
      { file_id: 'b', file_name: 'b', status: 'pending', progress: 0 },
    ] });
    withFluent(<StatusBar />);
    expect(screen.getByTestId('status-batch-queue').textContent).toBe('2 queued');
  });
});
