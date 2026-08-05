import type { E2EPage as Page } from '../webdriver/adapter';
import { BaseMonitor } from './base';

/**
 * M4：DOM 异常监控（Error Boundary / 意外弹窗 / 错误元素）。
 * 审计 F26：旧实现依赖 page.exposeFunction 注入 Node 回调——WebDriver 适配层
 * exposeFunction 为 no-op，告警桥永不触发。改为真实可达通道：
 *  - MutationObserver 仍由 evaluate 注入页面（真实 DOM 观察）；
 *  - 告警改经 __E2E_LOG_STREAM 上报（零延迟通道，与 M7/M8 同通道）：
 *    页面侧把告警以 code='dom_alert' 的 LogEntry 形状写入流；
 *  - 监控器游标轮询该流捕获 dom_alert 条目 → M4 WARN 触发
 *    （起点对齐当前流长度，不扫历史条目）。
 * 已核实：真实 DOM 无 role=alertdialog / .error-message / [data-error] /
 * .fluent-error 元素（settings-dialog 等均为 data-testid 形态），
 * 三个检测分支在真实应用中不会误报。
 */
export class DOMMonitor extends BaseMonitor {
  private cursor = 0;
  private timer: ReturnType<typeof setInterval> | null = null;

  async start(page: Page) {
    // 注入 MutationObserver 到页面（幂等：仅注入一次，窗口级观察）
    await page.evaluate(() => {
      const w = window as unknown as { __imgcore_dom_observer?: boolean };
      if (w.__imgcore_dom_observer) return;
      w.__imgcore_dom_observer = true;
      const report = (type: string, message: string) => {
        const stream = (window as unknown as { __E2E_LOG_STREAM?: Array<Record<string, unknown>> }).__E2E_LOG_STREAM;
        if (Array.isArray(stream)) {
          stream.push({
            ts: Date.now(), source: 'frontend', level: 'warn',
            code: 'dom_alert', message: `[${type}] ${message}`,
          });
        }
      };
      const observer = new MutationObserver((mutations) => {
        for (const mutation of mutations) {
          for (const node of mutation.addedNodes) {
            if (node instanceof HTMLElement) {
              // 检测 React Error Boundary
              if (node.hasAttribute('data-error-boundary')) {
                report('DOM_ERROR_BOUNDARY', 'Error Boundary appeared');
              }
              // 检测意外弹窗
              if (node.getAttribute('role') === 'alertdialog' && !node.hasAttribute('data-expected')) {
                report('DOM_UNEXPECTED_DIALOG', 'Unexpected dialog appeared');
              }
              // 检测错误提示
              if (node.matches?.('.error-message, [data-error], .fluent-error')) {
                report('DOM_ERROR_VISIBLE', 'Error element appeared in DOM');
              }
            }
          }
        }
      });
      observer.observe(document.body, { childList: true, subtree: true });
    }).catch(() => { /* 页面不可用期间忽略 */ });

    // 游标轮询流中的 dom_alert 条目（起点对齐：不扫历史）
    this.cursor = await page.evaluate(() =>
      (window as unknown as { __E2E_LOG_STREAM?: unknown[] }).__E2E_LOG_STREAM?.length ?? 0).catch(() => 0);
    this.timer = setInterval(async () => {
      try {
        const stream: Array<{ code?: string; message?: string }> = await page.evaluate(() =>
          (window as unknown as { __E2E_LOG_STREAM?: Array<{ code?: string; message?: string }> }).__E2E_LOG_STREAM ?? []);
        for (let i = this.cursor; i < stream.length; i++) {
          const e = stream[i];
          if (e.code !== 'dom_alert') continue;
          this.trigger({
            monitor: 'M4', level: 'WARN',
            message: e.message ?? 'dom alert',
          });
          this.cursor = stream.length;
          return;
        }
        this.cursor = stream.length;
      } catch { /* skip */ }
    }, 500);
  }

  async stop() { if (this.timer) clearInterval(this.timer); }
}
