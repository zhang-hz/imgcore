import { Page } from '@playwright/test';
import { BaseMonitor, TerminateReason } from './Watchdog';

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
    const onConsole = (msg: { type: () => string; text: () => string; stack: () => string | undefined }) => {
      const entry: LogEntry = {
        type: msg.type(),
        text: msg.text(),
        time: Date.now(),
        stack: msg.stack(),
      };
      ConsoleMonitor.buffer.push(entry);
      if (ConsoleMonitor.buffer.length > 500) ConsoleMonitor.buffer.shift();

      if (msg.type() === 'error') {
        this.trigger({
          monitor: 'M1', level: 'ERROR',
          message: `console.error: ${msg.text()}`,
          context: { stack: msg.stack() },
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
