// frontend/e2e/monitors/LogMonitor.ts
import { Page } from '@playwright/test';
import { BaseMonitor } from '../watchdog/Watchdog';

/** M7：后端日志流实时监控（__E2E_LOG_STREAM 零延迟通道，300ms 游标轮询） */
export class LogMonitor extends BaseMonitor {
  private timer: ReturnType<typeof setInterval> | null = null;
  private cursor = 0;
  private counts = new Map<string, number>();
  private errorLevel = false;
  private degraded = false;

  async start(page: Page) {
    this.timer = setInterval(async () => {
      try {
        const stream: any[] = await page.evaluate(() => (window as any).__E2E_LOG_STREAM ?? []);
        for (let i = this.cursor; i < stream.length; i++) {
          const e = stream[i];
          this.counts.set(e.code, (this.counts.get(e.code) ?? 0) + 1);
          if (e.level === 'error' && e.code !== 'invoke_error_expected') this.errorLevel = true;
          if (e.code === 'degraded') this.degraded = true;
          if (e.level === 'error') {
            this.trigger({ monitor: 'M7', level: 'ERROR', type: 'LOG', message: `error log: ${e.code} ${e.message}` });
          }
          if (e.code === 'degraded') {
            this.trigger({ monitor: 'M7', level: 'ANOMALY', type: '🛑 DEGRADATION',
              message: `degraded path taken: ${e.message}` });
          }
        }
        this.cursor = stream.length;
      } catch { /* 页面不可用期间跳过 */ }
    }, 300);
  }
  async stop() { if (this.timer) clearInterval(this.timer); }
  getCount(code: string): number { return this.counts.get(code) ?? 0; }
  hasErrorLevel(): boolean { return this.errorLevel; }
  hasDegraded(): boolean { return this.degraded; }
}
