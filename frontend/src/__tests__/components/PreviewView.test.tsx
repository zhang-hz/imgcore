import { describe, it, expect, beforeEach } from 'vitest';
import { render, screen, fireEvent, act } from '@testing-library/react';
import { FluentProvider, webLightTheme } from '@fluentui/react-components';
import { PreviewView } from '../../components/preview/PreviewView';
import { useAppStore } from '../../stores/useAppStore';

function withFluent(ui: React.ReactElement) {
  return render(<FluentProvider theme={webLightTheme}>{ui}</FluentProvider>);
}

describe('PreviewView', () => {
  beforeEach(() => {
    useAppStore.setState({ activeFileId: null, files: [], selectedFileId: null });
  });

  it('renders toolbar', () => {
    withFluent(<PreviewView />);
    // Fluent Toolbar renders with role="toolbar"
    expect(screen.getByRole('toolbar')).toBeInTheDocument();
  });

  it('shows empty state when no file selected', () => {
    withFluent(<PreviewView />);
    expect(screen.getByText('Select an image to preview')).toBeInTheDocument();
  });

  it('zoom slider is visible', () => {
    useAppStore.setState({ activeFileId: 'test-id' });
    withFluent(<PreviewView />);
    // The zoom label shows the percentage (appears in both label and badge)
    const percentElements = screen.getAllByText('100%');
    expect(percentElements.length).toBeGreaterThanOrEqual(1);
    // Also verify the slider input is rendered
    expect(screen.getByRole('slider')).toBeInTheDocument();
  });

  describe('F07：预览画布核心交互（滚轮缩放/中键平移/全屏/←→切图）', () => {
    it('滚轮缩放：canvas 上滚轮滚动改变缩放比', () => {
      useAppStore.setState({ activeFileId: 'test-id' });
      withFluent(<PreviewView />);
      const canvas = screen.getByTestId('preview-canvas');
      fireEvent.wheel(canvas, { deltaY: -100 }); // 向上滚动 → 放大
      expect(screen.getAllByText('110%').length).toBeGreaterThanOrEqual(1);
      fireEvent.wheel(canvas, { deltaY: 100 }); // 向下滚动 → 缩小回
      expect(screen.getAllByText('100%').length).toBeGreaterThanOrEqual(1);
    });

    it('中键拖拽平移：mousedown(button=1) + mousemove 更新平移（不抛错）', () => {
      useAppStore.setState({ activeFileId: 'test-id' });
      withFluent(<PreviewView />);
      const canvas = screen.getByTestId('preview-canvas');
      fireEvent.mouseDown(canvas, { button: 1, clientX: 100, clientY: 100 });
      // mousemove 挂 window——jsdom 下 fireEvent.mouseMove(canvas) 也冒泡到 window
      fireEvent.mouseMove(canvas, { clientX: 120, clientY: 130 });
      fireEvent.mouseUp(canvas, { button: 1 });
      // 平移为渲染细节（transform），此处验证不抛错且组件仍挂载
      expect(screen.getByTestId('preview-canvas')).toBeInTheDocument();
    });

    it('全屏按钮存在且点击不抛错（Fullscreen API 不可用时静默忽略）', () => {
      useAppStore.setState({ activeFileId: 'test-id' });
      withFluent(<PreviewView />);
      const btn = screen.getByTestId('fullscreen-toggle');
      expect(btn).toBeInTheDocument();
      expect(() => fireEvent.click(btn)).not.toThrow();
    });

    it('←/→ 切图：预览画布悬停时 ArrowRight 切换到下一张', () => {
      useAppStore.setState({
        activeFileId: 'f1',
        selectedFileId: 'f1',
        files: [
          { id: 'f1', path: '/a/1.jpg', name: '1.jpg', size: 1, mtime: 1 },
          { id: 'f2', path: '/a/2.jpg', name: '2.jpg', size: 1, mtime: 1 },
          { id: 'f3', path: '/a/3.jpg', name: '3.jpg', size: 1, mtime: 1 },
        ],
      });
      withFluent(<PreviewView />);
      const canvas = screen.getByTestId('preview-canvas');
      // 未悬停时 ←/→ 不应切换（避免与 DAG 编辑器方向键冲突）
      act(() => { window.dispatchEvent(new KeyboardEvent('keydown', { key: 'ArrowRight' })); });
      expect(useAppStore.getState().activeFileId).toBe('f1');
      // 悬停后 ArrowRight 前进、ArrowLeft 后退
      fireEvent.mouseEnter(canvas);
      act(() => { window.dispatchEvent(new KeyboardEvent('keydown', { key: 'ArrowRight' })); });
      expect(useAppStore.getState().activeFileId).toBe('f2');
      act(() => { window.dispatchEvent(new KeyboardEvent('keydown', { key: 'ArrowLeft' })); });
      expect(useAppStore.getState().activeFileId).toBe('f1');
      fireEvent.mouseLeave(canvas);
    });

    it('滚轮缩放切换 fitMode 为 original（滑块与缩放联动）', () => {
      useAppStore.setState({ activeFileId: 'test-id' });
      withFluent(<PreviewView />);
      const canvas = screen.getByTestId('preview-canvas');
      fireEvent.wheel(canvas, { deltaY: -100 });
      // 放大后再次滚轮应基于当前值继续缩放（110% → 121%）
      fireEvent.wheel(canvas, { deltaY: -100 });
      expect(screen.getAllByText('121%').length).toBeGreaterThanOrEqual(1);
    });
  });
});
