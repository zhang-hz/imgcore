import { test as base, Page } from '@playwright/test';
import { Watchdog } from '../watchdog/Watchdog';

interface TestFixtures {
  watchdog: Watchdog;
}

export const test = base.extend<TestFixtures>({
  watchdog: async ({ page }, use) => {
    const watchdog = new Watchdog(page);
    const testTimeout = setTimeout(() => {
      watchdog.forceTerminate({
        monitor: 'M3', level: 'TIMEOUT',
        message: 'Test exceeded 60s timeout',
      });
    }, 60_000);

    watchdog.onTerminate((reason) => {
      console.error(`\n🚨 WATCHDOG: [${reason.monitor}] ${reason.level} — ${reason.message}`);
    });

    await watchdog.arm();
    await use(watchdog);
    await watchdog.disarm();
    clearTimeout(testTimeout);
  },
});

export { expect } from '@playwright/test';
