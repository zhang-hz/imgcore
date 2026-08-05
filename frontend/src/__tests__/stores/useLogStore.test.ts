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

  // --- F10/F16：日志三通道（log_entry 桥 / batch_progress.logs /
  // preview_updated.logs）重复投递去重 ---

  it('addMany 去重：三通道重复投递同一条目只保留一次', () => {
    const entry: LogEntry = {
      ts: 42, source: 'backend', level: 'info', code: 'write_done', message: 'ok',
      batchId: 'b1', fileId: 'f1',
    };
    useLogStore.getState().addMany([entry]); // log_entry 桥
    useLogStore.getState().addMany([entry]); // batch_progress.logs 通道重复
    useLogStore.getState().addMany([{ ...entry }]); // preview_updated.logs 通道重复
    expect(useLogStore.getState().logs).toHaveLength(1);
    // E2E 流同样只推送一次
    expect((window as any).__E2E_LOG_STREAM).toHaveLength(1);
  });

  it('addMany 本批内重复条目也去重', () => {
    const entry: LogEntry = {
      ts: 7, source: 'backend', level: 'warn', code: 'node_skipped', message: 'skip',
    };
    useLogStore.getState().addMany([entry, entry, { ...entry }]);
    expect(useLogStore.getState().logs).toHaveLength(1);
  });

  it('add 去重：同指纹条目已存在则不重复追加', () => {
    const nowSpy = vi.spyOn(Date, 'now').mockReturnValue(12345);
    try {
      useLogStore.getState().add({ level: 'info', code: 'dup', message: 'm' });
      useLogStore.getState().add({ level: 'info', code: 'dup', message: 'm' });
      expect(useLogStore.getState().logs).toHaveLength(1);
    } finally {
      nowSpy.mockRestore();
    }
  });

  it('指纹含 message/code：同 ts 不同内容不误去重', () => {
    const nowSpy = vi.spyOn(Date, 'now').mockReturnValue(999);
    try {
      useLogStore.getState().add({ level: 'info', code: 'write_done', message: 'a.png' });
      useLogStore.getState().add({ level: 'info', code: 'write_done', message: 'b.png' });
      useLogStore.getState().add({ level: 'warn', code: 'node_skipped', message: 'a.png' });
      expect(useLogStore.getState().logs).toHaveLength(3);
    } finally {
      nowSpy.mockRestore();
    }
  });
});
