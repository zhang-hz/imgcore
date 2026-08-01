import type { E2EPage as Page } from '../webdriver/adapter';
import { BaseMonitor } from './base';

export class ProcessMonitor extends BaseMonitor {
  private checkInterval: ReturnType<typeof setInterval> | null = null;

  async start(page: Page) {
    this.checkInterval = setInterval(async () => {
      try {
        await page.evaluate(() => true);
      } catch {
        this.trigger({
          monitor: 'M2', level: 'CRITICAL',
          message: 'WebDriver connection lost - page unresponsive',
        });
      }
    }, 2000);
  }

  async stop() {
    if (this.checkInterval) clearInterval(this.checkInterval);
  }
}
