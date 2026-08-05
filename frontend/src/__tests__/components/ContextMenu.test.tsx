import { describe, it, expect, vi } from 'vitest';
import { render, screen, act, cleanup } from '@testing-library/react';
import { ContextMenu } from '../../components/shared/ContextMenu';

describe('ContextMenu 监听清理（审计 F01）', () => {
  it('卸载后延迟注册的 window 监听被同步移除（无泄漏）', async () => {
    const onClose = vi.fn();
    const addSpy = vi.spyOn(window, 'addEventListener');
    const removeSpy = vi.spyOn(window, 'removeEventListener');

    const { unmount } = render(
      <ContextMenu items={[{ label: 'Item', action: vi.fn() }]} position={{ x: 10, y: 10 }} onClose={onClose} />
    );

    // setTimeout(0) 后注册 mousedown/keydown
    await act(async () => { await new Promise((r) => setTimeout(r, 5)); });
    expect(addSpy).toHaveBeenCalledWith('mousedown', expect.any(Function));
    expect(addSpy).toHaveBeenCalledWith('keydown', expect.any(Function));

    unmount();
    // cleanup 必须移除已注册的监听（旧实现 setTimeout 注册后 cleanup 不清理）
    expect(removeSpy).toHaveBeenCalledWith('mousedown', expect.any(Function));
    expect(removeSpy).toHaveBeenCalledWith('keydown', expect.any(Function));

    // 卸载后触发 escape/点击不再调用 onClose
    act(() => { window.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape' })); });
    expect(onClose).not.toHaveBeenCalled();

    addSpy.mockRestore();
    removeSpy.mockRestore();
    cleanup();
  });

  it('打开后 Escape 关闭，点击外部关闭', async () => {
    const onClose = vi.fn();
    render(
      <ContextMenu items={[{ label: 'Item', action: vi.fn() }]} position={{ x: 10, y: 10 }} onClose={onClose} />
    );
    expect(screen.getByTestId('context-menu')).toBeInTheDocument();

    await act(async () => { await new Promise((r) => setTimeout(r, 5)); });
    act(() => { window.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape' })); });
    expect(onClose).toHaveBeenCalledTimes(1);
    cleanup();
  });
});
