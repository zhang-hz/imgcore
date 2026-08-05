import { describe, it, expect, vi, beforeEach } from 'vitest';
import { render, act } from '@testing-library/react';
import { LogView } from '../../components/log/LogView';
import { useLogStore } from '../../stores/useLogStore';

describe('LogView 自动滚动（审计 F01）', () => {
  beforeEach(() => {
    useLogStore.getState().clear();
    (window as any).__E2E_LOG_STREAM = [];
  });

  it('日志达到 1000 上限（logs.length 恒定）后新日志仍触发自动滚动', () => {
    // 填充 1000 条（ring buffer 上限——旧实现依赖 logs.length，此后恒 1000 不触发）
    for (let i = 0; i < 1000; i++) {
      useLogStore.getState().add({ level: 'info', code: 'x', message: `m${i}` });
    }
    expect(useLogStore.getState().logs).toHaveLength(1000);

    // spy scrollTop 赋值（effect 通过 listRef.current.scrollTop = scrollHeight 触发）
    const scrollSpy = vi.spyOn(HTMLElement.prototype, 'scrollTop', 'set');

    render(<LogView />);

    // 新日志到达（length 仍为 1000）：依赖数组引用必须再次触发滚动
    act(() => {
      useLogStore.getState().add({ level: 'info', code: 'y', message: 'new log' });
    });
    expect(useLogStore.getState().logs).toHaveLength(1000);
    expect(scrollSpy.mock.calls.length).toBeGreaterThanOrEqual(1);

    scrollSpy.mockRestore();
  });
});
