// frontend/e2e/helpers/app.ts — fixture 三件套（brief Task 11 Step 2）：
//   1. 全装配：armFullWatchdog(M1-M9) + 60s 超时 forceTerminate + onTerminate 日志
//   2. afterEach 全局断言（AND，spec §12.5）：error 日志 / degraded 日志 / 监控告警
//      —— 预期错误测试（08-errors.spec 等）经 __EXPECT_ERRORS 全局标记或
//      testInfo.tags/annotations 豁免（与 LogMonitor 的 invoke_error_expected 约定一致）
//   3. 清理：clearTimeout + disarmFullWatchdog（对称拆除 M7-M9 + 工厂 tick）
import { test as base, TestInfo } from '@playwright/test';
import { armFullWatchdog, disarmFullWatchdog } from '../monitors/WatchdogFactory';
import { Watchdog } from '../watchdog/Watchdog';

interface TestFixtures { watchdog: Watchdog; }

/** 测试声明预期错误（08-errors.spec 在 describe 级 beforeEach 设置，afterEach 清除） */
export function expectErrors() {
  (globalThis as Record<string, unknown>).__EXPECT_ERRORS = true;
}

export function expectNoErrors() {
  delete (globalThis as Record<string, unknown>).__EXPECT_ERRORS;
}

function isExpectErrors(testInfo: TestInfo): boolean {
  if ((globalThis as Record<string, unknown>).__EXPECT_ERRORS) return true;
  if (testInfo.tags.includes('expect-errors')) return true;
  return testInfo.annotations.some((a) => a.type === 'expect-errors');
}

export const test = base.extend<TestFixtures>({
  watchdog: async ({ page }, use, testInfo) => {
    // 三件套 1：全装配（M1-M9）
    const watchdog = await armFullWatchdog(page);
    const timeout = setTimeout(() => watchdog.forceTerminate({
      monitor: 'M3', level: 'TIMEOUT', message: 'Test exceeded 60s timeout',
    }), 60_000);
    watchdog.onTerminate((reason) => console.error(`🚨 WATCHDOG: [${reason.monitor}] ${reason.level} — ${reason.message}`));

    try {
      await use(watchdog);
    } finally {
      // 三件套 2：afterEach 全局断言（AND，spec §12.5）
      const stream: Array<{ level?: string; code?: string; message?: string }> = (
        await page.evaluate(() => (window as { __E2E_LOG_STREAM?: unknown[] }).__E2E_LOG_STREAM ?? []).catch(() => [])
      ) as Array<{ level?: string; code?: string; message?: string }>;
      const errors = stream.filter((e) => e.level === 'error' && e.code !== 'invoke_error_expected');
      const degraded = stream.filter((e) => e.code === 'degraded');
      const alerts = watchdog.getDegradationAlerts();
      const failures: string[] = [];
      if (errors.length > 0) failures.push(`error 级日志 ${errors.length} 条: ${JSON.stringify(errors.slice(-3))}`);
      if (degraded.length > 0) failures.push(`degraded 日志 ${degraded.length} 条`);
      if (alerts.length > 0) failures.push(`监控告警: ${alerts.map((a) => a.message).join('; ')}`);
      // testInfo 标记跳过预期 error 的测试（如 08-errors.spec）——__EXPECT_ERRORS 或 tags/annotations
      if (failures.length > 0 && !isExpectErrors(testInfo)) {
        throw new Error(`GLOBAL ASSERT FAILED (AND): ${failures.join(' | ')}`);
      }

      // 三件套 3：清理
      clearTimeout(timeout);
      await disarmFullWatchdog(watchdog, page);
    }
  },
});

export { expect } from '@playwright/test';
