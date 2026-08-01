import type { E2EPage as Page } from '../webdriver/adapter';
import { BaseMonitor } from './base';

interface Timer { start: number; timeout: number; }

export class TimeoutWatchdog extends BaseMonitor {
  private timers: Map<string, Timer> = new Map();
  private tickInterval: ReturnType<typeof setInterval> | null = null;

  async start(_page: Page) {
    this.tickInterval = setInterval(() => {
      const now = Date.now();
      for (const [name, timer] of this.timers) {
        if (now - timer.start > timer.timeout) {
          this.trigger({
            monitor: 'M3', level: 'TIMEOUT',
            message: `Step "${name}" timed out after ${timer.timeout}ms`,
          });
          this.timers.delete(name);
          return;
        }
      }
    }, 500);
  }

  async stop() {
    if (this.tickInterval) clearInterval(this.tickInterval);
    this.timers.clear();
  }

  startStep(name: string, timeoutMs = 15_000) {
    this.timers.set(name, { start: Date.now(), timeout: timeoutMs });
  }

  endStep(name: string) {
    this.timers.delete(name);
  }
}
