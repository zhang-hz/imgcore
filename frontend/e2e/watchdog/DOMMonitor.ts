import type { E2EPage as Page } from '../webdriver/adapter';
import { BaseMonitor } from './base';

export class DOMMonitor extends BaseMonitor {
  async start(page: Page) {
    // 注入 MutationObserver 到页面
    await page.evaluate(() => {
      const observer = new MutationObserver((mutations) => {
        for (const mutation of mutations) {
          for (const node of mutation.addedNodes) {
            if (node instanceof HTMLElement) {
              // 检测 React Error Boundary
              if (node.hasAttribute('data-error-boundary')) {
                window.dispatchEvent(new CustomEvent('__watchdog_alert', {
                  detail: { type: 'DOM_ERROR_BOUNDARY', message: 'Error Boundary appeared' },
                }));
              }
              // 检测意外弹窗
              if (node.getAttribute('role') === 'alertdialog' && !node.hasAttribute('data-expected')) {
                window.dispatchEvent(new CustomEvent('__watchdog_alert', {
                  detail: { type: 'DOM_UNEXPECTED_DIALOG', message: 'Unexpected dialog appeared' },
                }));
              }
              // 检测错误提示
              if (node.matches?.('.error-message, [data-error], .fluent-error')) {
                window.dispatchEvent(new CustomEvent('__watchdog_alert', {
                  detail: { type: 'DOM_ERROR_VISIBLE', message: 'Error element appeared in DOM' },
                }));
              }
            }
          }
        }
      });
      observer.observe(document.body, { childList: true, subtree: true });
    });

    // 监听自定义告警事件
    await page.exposeFunction('__watchdog_dom_alert', (detail: { type: string; message: string }) => {
      this.trigger({
        monitor: 'M4', level: 'WARN',
        message: `[${detail.type}] ${detail.message}`,
      });
    });

    await page.evaluate(() => {
      window.addEventListener('__watchdog_alert', (e: Event) => {
        const detail = (e as CustomEvent).detail;
        (window as unknown as Record<string, (d: unknown) => void>).__watchdog_dom_alert(detail);
      });
    });
  }

  async stop() {
    // 无需清理，页面关闭即可
  }
}
