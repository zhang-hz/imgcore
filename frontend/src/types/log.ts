export type LogLevel = 'info' | 'success' | 'warn' | 'error';
export interface LogEntry {
  ts: number;
  source: 'frontend' | 'backend';
  level: LogLevel;
  code: string;
  message: string;
  batchId?: string;
  fileId?: string;
  executionId?: string;
  nodeId?: string;
  durationMs?: number;
}
