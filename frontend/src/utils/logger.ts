type LogLevel = 'DEBUG' | 'INFO' | 'WARN' | 'ERROR';

class Logger {
  private prefix = '[imgcore]';

  async log(level: LogLevel, message: string, meta?: Record<string, unknown>) {
    if (import.meta.env.DEV) {
      const fn = level === 'ERROR' ? console.error
        : level === 'WARN' ? console.warn
        : level === 'INFO' ? console.info
        : console.debug;
      fn(`${this.prefix} ${message}`, meta ?? '');
      return;
    }
    // 生产模式通过 Tauri invoke
    try {
      const { invoke } = await import('@tauri-apps/api/core');
      invoke('log_event', { level, message, meta: meta ?? {} });
    } catch {
      // 静默失败—日志系统不可用时不影响用户操作
    }
  }

  debug(msg: string, meta?: Record<string, unknown>) { this.log('DEBUG', msg, meta); }
  info(msg: string, meta?: Record<string, unknown>) { this.log('INFO', msg, meta); }
  warn(msg: string, meta?: Record<string, unknown>) { this.log('WARN', msg, meta); }
  error(msg: string, meta?: Record<string, unknown>) { this.log('ERROR', msg, meta); }
}

export const logger = new Logger();
