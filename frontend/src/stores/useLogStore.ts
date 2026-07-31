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

export const useLogStore = create<LogState>((set, get) => ({
  logs: [],
  add: (e) => {
    const entry: LogEntry = {
      ...e, ts: Date.now(), source: e.source ?? 'frontend',
      level: e.level as LogLevel,
    };
    set((s) => ({ logs: [...s.logs.slice(-(MAX_LOGS - 1)), entry] }));
    appendStream(entry);
  },
  addMany: (entries) => {
    if (entries.length === 0) return;
    set((s) => ({ logs: [...s.logs.slice(-(MAX_LOGS - entries.length)), ...entries] }));
    for (const e of entries) appendStream(e);
  },
  clear: () => set({ logs: [] }),
  byCode: (code) => get().logs.filter((l) => l.code === code),
}));
