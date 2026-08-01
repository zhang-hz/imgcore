import type { E2EPage as Page } from '../webdriver/adapter';
import { BaseMonitor, TerminateReason } from './base';

export interface LogEntry {
  type: string;
  text: string;
  time: number;
  stack?: string;
}

export class ConsoleMonitor extends BaseMonitor {
  private static buffer: LogEntry[] = [];
  private cleanupFns: Array<() => void> = [];

  async start(page: Page) {
    // 注：Playwright 1.62 的 ConsoleMessage 不再提供 stack()（类型已移除），
    // 结构类型标记为可选以兼容（缺失时 entry.stack 为 undefined）。
    const onConsole = (msg: { type: () => string; text: () => string; stack?: () => string | undefined }) => {
      const entry: LogEntry = {
        type: msg.type(),
        text: msg.text(),
        time: Date.now(),
        stack: msg.stack?.(),
      };
      ConsoleMonitor.buffer.push(entry);
      if (ConsoleMonitor.buffer.length > 500) ConsoleMonitor.buffer.shift();

      if (msg.type() === 'error') {
        this.trigger({
          monitor: 'M1', level: 'ERROR',
          message: `console.error: ${msg.text()}`,
          context: { stack: msg.stack?.() },
        });
      }
    };

    const onPageError = (err: Error) => {
      this.trigger({
        monitor: 'M1', level: 'ERROR',
        message: `Uncaught exception: ${err.message}`,
        context: { stack: err.stack },
      });
    };

    const onCrash = () => {
      this.trigger({
        monitor: 'M2', level: 'CRITICAL',
        message: 'Page crashed!',
      });
    };

    page.on('console', onConsole);
    page.on('pageerror', onPageError);
    page.on('crash', onCrash);

    this.cleanupFns = [
      () => page.removeListener('console', onConsole),
      () => page.removeListener('pageerror', onPageError),
      () => page.removeListener('crash', onCrash),
    ];
  }

  async stop() {
    this.cleanupFns.forEach(fn => fn());
  }

  static getBuffer(): LogEntry[] {
    return [...ConsoleMonitor.buffer];
  }
}
