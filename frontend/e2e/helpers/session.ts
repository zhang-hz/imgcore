// frontend/e2e/helpers/session.ts — vitest fixture 三件套（替代 Playwright helpers/app.ts）：
//   1. 会话：beforeAll 建立单例 WebDriver 会话（createTauriSession），afterAll 关闭
//   2. 全装配：beforeEach armFullWatchdog(M1-M9) + 60s 超时 forceTerminate + onTerminate 日志
//   3. afterEach 全局断言（AND，spec §12.5）：error 日志 / degraded 日志 / 监控告警
//      —— 预期错误测试经 __EXPECT_ERRORS 全局标记豁免（与 LogMonitor 的
//      invoke_error_expected 约定一致）；随后对称拆除（clearTimeout + disarm）
// 用法（spec）：import { page, expectVisible, expectCount, expectText, expectPoll } from '../helpers/session';
import { afterAll, afterEach, beforeAll, beforeEach } from 'vitest';
import { closeSession, createTauriSession, type E2EPage } from '../webdriver/adapter';
import { armFullWatchdog, disarmFullWatchdog } from '../monitors/WatchdogFactory';
import type { Watchdog } from '../watchdog/Watchdog';

export let page: E2EPage;
let watchdog: Watchdog | null = null;
let timeoutHandle: ReturnType<typeof setTimeout> | null = null;

/** 测试声明预期错误（08-errors.spec 等场景）：afterEach 全局断言据此豁免 */
export function expectErrors() {
  (globalThis as Record<string, unknown>).__EXPECT_ERRORS = true;
}

export function expectNoErrors() {
  delete (globalThis as Record<string, unknown>).__EXPECT_ERRORS;
}

function isExpectErrors(): boolean {
  return Boolean((globalThis as Record<string, unknown>).__EXPECT_ERRORS);
}

beforeAll(async () => {
  page = await createTauriSession();
}, 120_000);

afterAll(async () => {
  if (page) await closeSession(page);
});

beforeEach(async () => {
  // 三件套 1：全装配（M1-M9）
  watchdog = await armFullWatchdog(page);
  timeoutHandle = setTimeout(() => watchdog?.forceTerminate({
    monitor: 'M3', level: 'TIMEOUT', message: 'Test exceeded 60s timeout',
  }), 60_000);
  watchdog.onTerminate((reason) => console.error(`🚨 WATCHDOG: [${reason.monitor}] ${reason.level} — ${reason.message}`));
}, 120_000);

afterEach(async () => {
  // 三件套 2：afterEach 全局断言（AND，spec §12.5）
  const stream: Array<{ level?: string; code?: string; message?: string }> = (
    await page.evaluate(() => (window as { __E2E_LOG_STREAM?: unknown[] }).__E2E_LOG_STREAM ?? []).catch(() => [])
  ) as Array<{ level?: string; code?: string; message?: string }>;
  const errors = stream.filter((e) => e.level === 'error' && e.code !== 'invoke_error_expected');
  const degraded = stream.filter((e) => e.code === 'degraded');
  const alerts = watchdog?.getDegradationAlerts() ?? [];
  const failures: string[] = [];
  if (errors.length > 0) failures.push(`error 级日志 ${errors.length} 条: ${JSON.stringify(errors.slice(-3))}`);
  if (degraded.length > 0) failures.push(`degraded 日志 ${degraded.length} 条`);
  if (alerts.length > 0) failures.push(`监控告警: ${alerts.map((a) => a.message).join('; ')}`);
  if (failures.length > 0 && !isExpectErrors()) {
    throw new Error(`GLOBAL ASSERT FAILED (AND): ${failures.join(' | ')}`);
  }

  // 三件套 3：清理
  if (timeoutHandle) { clearTimeout(timeoutHandle); timeoutHandle = null; }
  const wd = watchdog;
  watchdog = null;
  if (wd) await disarmFullWatchdog(wd, page);
});

// —— spec 断言出口（webdriver/expect.ts 薄封装）——
export { expectVisible, expectNotVisible, expectCount, expectText, expectPoll } from '../webdriver/expect';
