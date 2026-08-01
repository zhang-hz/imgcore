// frontend/e2e/monitors/UnexpectedToastMonitor.ts
import type { E2EPage as Page } from '../webdriver/adapter';
import { BaseMonitor } from '../watchdog/Watchdog';

/** M9：非预期 toast 检测（markExpected 声明预期；其余出现 → ANOMALY） */
export class UnexpectedToastMonitor extends BaseMonitor {
  private expected = new Set<string>();
  private timer: ReturnType<typeof setInterval> | null = null;
  markExpected(testid: string) { this.expected.add(testid); }
  async start(page: Page) {
    this.timer = setInterval(async () => {
      try {
        const toasts: string[] = await page.evaluate(() =>
          // 真实 DOM 探测（Part 1 report）：toast 为 toast-item / toast-container，
          // 不存在 error-toast（旧选择器失效）——显式改为 toast-item
          Array.from(document.querySelectorAll('[data-testid="toast-item"]'))
            .map((el) => el.getAttribute('data-testid') ?? ''));
        for (const t of toasts) {
          if (!this.expected.has(t)) {
            this.trigger({ monitor: 'M9', level: 'ANOMALY', type: 'UNEXPECTED',
              message: `unexpected toast: ${t}` });
            this.expected.add(t); // 防重复触发
          }
        }
      } catch { /* skip */ }
    }, 500);
  }
  async stop() { if (this.timer) clearInterval(this.timer); }
}
