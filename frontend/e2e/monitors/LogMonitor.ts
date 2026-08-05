// frontend/e2e/monitors/LogMonitor.ts
import type { E2EPage as Page } from '../webdriver/adapter';
import { BaseMonitor } from '../watchdog/Watchdog';

/** M7：后端日志流实时监控（__E2E_LOG_STREAM 零延迟通道，300ms 游标轮询） */
export class LogMonitor extends BaseMonitor {
  private timer: ReturnType<typeof setInterval> | null = null;
  private cursor = 0;
  private counts = new Map<string, number>();
  private errorLevel = false;
  private degraded = false;

  async start(page: Page) {
    // 审计 F26：起点对齐——游标从当前流长度开始，不扫历史条目。
    // 旧实现 cursor 从 0 起：前序测试的 error/degraded 条目（如 08-errors 的
    // 预期 invoke_error、12 自测注入）会被本测试的 M7 扫到并告警；afterEach
    // 收集全部告警类型后即造成跨测试假阳性。
    this.cursor = await page.evaluate(() =>
      (window as any).__E2E_LOG_STREAM?.length ?? 0).catch(() => 0);
    this.timer = setInterval(async () => {
      try {
        const stream: any[] = await page.evaluate(() => (window as any).__E2E_LOG_STREAM ?? []);
        for (let i = this.cursor; i < stream.length; i++) {
          const e = stream[i];
          this.counts.set(e.code, (this.counts.get(e.code) ?? 0) + 1);
          const expected = e.code === 'invoke_error_expected';
          if (e.level === 'error' && !expected) this.errorLevel = true;
          if (e.code === 'degraded') this.degraded = true;
          // 预期错误（invoke_error_expected 约定）不触发强制终止；
          // 与 hasErrorLevel() 的排除逻辑保持一致
          if (e.level === 'error' && !expected) {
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
