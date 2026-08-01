// frontend/e2e/monitors/UnexpectedToastMonitor.ts
import type { E2EPage as Page } from '../webdriver/adapter';
import { BaseMonitor } from '../watchdog/Watchdog';

/** M9：非预期 toast 检测（markExpectedToast 声明预期；其余出现 → ANOMALY）。
 * 竞态闩锁：同一 testid 一旦触发过 ANOMALY 即加入 expected 集（不再重复触发）；
 * 触发后整体停止扫描（避免对同一批 toast 重复 trigger）。
 * API 与 spec §12 约定对齐：markExpectedToast(page, testid)——page 仅为
 * 签名占位（声明预期只需 testid，无需探测页面）。 */
export class UnexpectedToastMonitor extends BaseMonitor {
  private expected = new Set<string>();
  private timer: ReturnType<typeof setInterval> | null = null;
  markExpectedToast(_page: Page, testid: string) { this.expected.add(testid); }
  async start(page: Page) {
    this.timer = setInterval(async () => {
      if (this.triggered) return; // 闩锁：已触发过 ANOMALY——停止扫描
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
            this.expected.add(t); // 防重复触发（同一 testid 只报一次）
            return;
          }
        }
      } catch { /* skip */ }
    }, 500);
  }
  async stop() { if (this.timer) clearInterval(this.timer); }
}
