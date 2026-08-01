import type { E2EPage as Page } from '../webdriver/adapter';
import { BaseMonitor, StateSnapshot } from './base';

export class BehaviorMonitor extends BaseMonitor {
  async start(_page: Page) {}

  async stop() {}

  // 🛑 规则 1: 操作后 UI 无变化（DOM 指纹比对）
  async expectResponsive(page: Page, operation: () => Promise<void>, label: string) {
    const before = await this.captureSnapshot(page);
    await operation();
    const after = await this.captureSnapshot(page);

    if (before.digest === after.digest) {
      this.trigger({
        monitor: 'M6', level: 'ANOMALY',
        type: '🛑 DEGRADATION',
        message: `"${label}" produced no UI change — possible silent degradation`,
        context: { before, after },
      });
    }
  }

  // 🛑 规则 2: 状态切换无效
  async expectStateTransition(
    page: Page,
    action: () => Promise<void>,
    stateCheck: () => Promise<boolean>,
    label: string
  ) {
    const before = await stateCheck();
    await action();
    const after = await stateCheck();

    if (before === after) {
      this.trigger({
        monitor: 'M6', level: 'ANOMALY',
        type: '🛑 DEGRADATION',
        message: `"${label}" did not change state`,
      });
    }
  }

  // 🛑 规则 3: 元素交互无响应
  async expectElementResponds(
    page: Page,
    selector: string,
    action: string,
    attribute: string
  ) {
    const before = await page.evaluate(
      ({ sel, attr }: { sel: string; attr: string }) => {
        const el = document.querySelector(sel);
        return el?.getAttribute(attr);
      },
      { sel: selector, attr: attribute }
    );

    // 执行点击操作
    await page.click(selector);

    const after = await page.evaluate(
      ({ sel, attr }: { sel: string; attr: string }) => {
        const el = document.querySelector(sel);
        return el?.getAttribute(attr);
      },
      { sel: selector, attr: attribute }
    );

    if (before === after) {
      this.trigger({
        monitor: 'M6', level: 'ANOMALY',
        type: '🛑 DEGRADATION',
        message: `Click on "${selector}" did not change attribute "${attribute}"`,
      });
    }
  }

  private async captureSnapshot(page: Page): Promise<StateSnapshot> {
    return page.evaluate(() => {
      const hash = (str: string): string => {
        let h = 0;
        for (let i = 0; i < str.length; i++) {
          const char = str.charCodeAt(i);
          h = ((h << 5) - h) + char;
          h |= 0;
        }
        return h.toString(36);
      };
      return {
        digest: hash(document.body?.innerHTML || ''),
        visibleCount: document.querySelectorAll('*:not([hidden])').length,
        interactiveCount: document.querySelectorAll('button, input, select, [role="button"]').length,
        mode: document.querySelector('[data-testid="status-mode"]')?.textContent || null,
      };
    });
  }
}
