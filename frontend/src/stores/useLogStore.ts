import { create } from 'zustand';
import type { LogEntry, LogLevel } from '../types/log';

const MAX_LOGS = 1000;
const MAX_STREAM = 2000;
const LOG_EVENT = '__E2E_LOG_EVENT';

interface LogState {
  logs: LogEntry[];
  add: (e: Omit<LogEntry, 'ts' | 'source'> & { source?: 'frontend' | 'backend' }) => void;
  addMany: (entries: LogEntry[]) => void;
  clear: () => void;
  byCode: (code: string) => LogEntry[];
}

function appendStream(entry: LogEntry): void {
  const w = window as unknown as { __E2E_LOG_STREAM?: LogEntry[] };
  if (!Array.isArray(w.__E2E_LOG_STREAM)) w.__E2E_LOG_STREAM = [];
  w.__E2E_LOG_STREAM.push(entry);
  if (w.__E2E_LOG_STREAM.length > MAX_STREAM) {
    w.__E2E_LOG_STREAM = w.__E2E_LOG_STREAM.slice(-MAX_STREAM);
  }
  window.dispatchEvent(new CustomEvent<LogEntry>(LOG_EVENT, { detail: entry }));
}

// 日志三通道重复投递防护（审计 F10/F16）：log_entry 桥、batch_progress.logs、
// preview_updated.logs 各自持独立游标 drain 同一日志环——同一条目可能经
// 多个通道到达。后端条目无序号字段，用全字段指纹去重（ts 相同 + 内容相同
// 即视为同一条目）。
function entryKey(e: LogEntry): string {
  return [
    e.ts, e.source, e.level, e.code, e.message,
    e.batchId ?? '', e.fileId ?? '', e.executionId ?? '', e.nodeId ?? '', e.durationMs ?? '',
  ].join('|');
}

export const useLogStore = create<LogState>((set, get) => ({
  logs: [],
  add: (e) => {
    const entry: LogEntry = {
      ...e, ts: Date.now(), source: e.source ?? 'frontend',
      level: e.level as LogLevel,
    };
    // 去重（F10/F16）：同指纹条目已存在（多通道重复投递）则忽略
    if (get().logs.some((l) => entryKey(l) === entryKey(entry))) return;
    set((s) => ({ logs: [...s.logs.slice(-(MAX_LOGS - 1)), entry] }));
    appendStream(entry);
  },
  addMany: (entries) => {
    if (entries.length === 0) return;
    // 去重（F10/F16）：与既有条目及本批内条目均按指纹去重
    const existing = new Set(get().logs.map(entryKey));
    const seen = new Set<string>();
    const fresh = entries.filter((e) => {
      const k = entryKey(e);
      if (existing.has(k) || seen.has(k)) return false;
      seen.add(k);
      return true;
    });
    if (fresh.length === 0) return; // 全部重复（多通道重复投递）
    set((s) => ({ logs: [...s.logs.slice(-(MAX_LOGS - fresh.length)), ...fresh] }));
    for (const e of fresh) appendStream(e);
  },
  clear: () => set({ logs: [] }),
  byCode: (code) => get().logs.filter((l) => l.code === code),
}));
