// frontend/e2e/monitors/UnexpectedToastMonitor.ts
import type { E2EPage as Page } from '../webdriver/adapter';
import { BaseMonitor } from '../watchdog/Watchdog';

/**
 * M9：非预期 toast 检测（其余出现 → ANOMALY/UNEXPECTED）。
 * 审计 F26：旧实现按 testid 匹配（toast-item 无唯一 id，任何真实 toast 首条即
 * 误触发）且 markExpectedToast 零调用。按真实 DOM 重写：
 *  - 读取 toast 内容文本（title + message 拼接）比对期望集合（子串匹配）；
 *  - 真实接线：测试经 session.expectErrors() 声明预期错误时（Node 侧
 *    __EXPECT_ERRORS 标志），ApiClient 失败 toast（title 前缀 "Command failed"）
 *    视为预期（与 afterEach 全局 AND 的豁免语义一致）；其余 toast 仍属非预期；
 *  - markExpectedToast 保留（显式声明额外预期文本子串），page 仅为签名占位；
 *  - 竞态闩锁：一旦触发过 ANOMALY 即加入 expected 集（同一文本不再重复触发），
 *    触发后整体停止扫描（避免对同一批 toast 重复 trigger）。
 */
export class UnexpectedToastMonitor extends BaseMonitor {
  private expected = new Set<string>();
  private timer: ReturnType<typeof setInterval> | null = null;
  markExpectedToast(_page: Page, testid: string) { this.expected.add(testid); }

  /** 测试声明预期错误时（__EXPECT_ERRORS），API 失败 toast 属预期 */
  private static isExpectedErrorToast(): boolean {
    return Boolean((globalThis as Record<string, unknown>).__EXPECT_ERRORS);
  }

  async start(page: Page) {
    this.timer = setInterval(async () => {
      if (this.triggered) return; // 闩锁：已触发过 ANOMALY——停止扫描
      try {
        const toasts: string[] = await page.evaluate(() =>
          // 真实 DOM：toast 为 toast-item（唯一 testid），内容文本区分来源
          Array.from(document.querySelectorAll('[data-testid="toast-item"]'))
            .map((el) => (el.textContent ?? '').trim())
            .filter((t) => t.length > 0));
        for (const t of toasts) {
          const expected = [...this.expected].some((m) => t.includes(m)) ||
            (UnexpectedToastMonitor.isExpectedErrorToast() && t.includes('Command failed'));
          if (!expected) {
            this.trigger({ monitor: 'M9', level: 'ANOMALY', type: 'UNEXPECTED',
              message: `unexpected toast: ${t.slice(0, 120)}` });
            this.expected.add(t); // 防重复触发（同一文本只报一次）
            return;
          }
        }
      } catch { /* skip */ }
    }, 500);
  }
  async stop() { if (this.timer) clearInterval(this.timer); }
}
