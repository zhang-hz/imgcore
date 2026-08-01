import { describe, it, expect, beforeEach } from 'vitest';
import { useLogStore } from '../../stores/useLogStore';
import type { LogEntry } from '../../types/log';

describe('useLogStore', () => {
  beforeEach(() => {
    useLogStore.getState().clear();
    // 清理 window 流（jsdom 环境）
    (window as any).__E2E_LOG_STREAM = [];
  });

  it('add appends with ts and source frontend', () => {
    useLogStore.getState().add({ level: 'info', code: 'invoke_ok', message: 'files.list' });
    const logs = useLogStore.getState().logs;
    expect(logs).toHaveLength(1);
    expect(logs[0].source).toBe('frontend');
    expect(logs[0].ts).toBeGreaterThan(0);
  });

  it('addMany appends backend entries', () => {
    const entries: LogEntry[] = [
      { ts: 1, source: 'backend', level: 'info', code: 'decode_done', message: 'ok' },
      { ts: 2, source: 'backend', level: 'warn', code: 'node_skipped', message: 'skip' },
    ];
    useLogStore.getState().addMany(entries);
    expect(useLogStore.getState().logs).toHaveLength(2);
  });

  it('ring buffer caps at 1000', () => {
    for (let i = 0; i < 1050; i++) {
      useLogStore.getState().add({ level: 'info', code: 'x', message: String(i) });
    }
    expect(useLogStore.getState().logs).toHaveLength(1000);
  });

  it('maintains window.__E2E_LOG_STREAM for E2E', () => {
    useLogStore.getState().add({ level: 'error', code: 'decode_error', message: 'bad' });
    const stream = (window as any).__E2E_LOG_STREAM as LogEntry[];
    expect(stream.length).toBeGreaterThanOrEqual(1);
    expect(stream[stream.length - 1].code).toBe('decode_error');
  });

  it('dispatches __E2E_LOG_EVENT custom event', () => {
    let received: LogEntry | null = null;
    window.addEventListener('__E2E_LOG_EVENT', ((e: CustomEvent) => { received = e.detail; }) as any);
    useLogStore.getState().add({ level: 'warn', code: 'degraded', message: 'fallback' });
    expect((received as LogEntry | null)?.code).toBe('degraded');
  });

  it('byCode filters', () => {
    useLogStore.getState().add({ level: 'info', code: 'invoke_ok', message: 'a' });
    useLogStore.getState().add({ level: 'info', code: 'invoke_ok', message: 'b' });
    useLogStore.getState().add({ level: 'warn', code: 'node_skipped', message: 'c' });
    expect(useLogStore.getState().byCode('invoke_ok')).toHaveLength(2);
  });
});
