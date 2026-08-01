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
// 测试开始时的 __E2E_LOG_STREAM 长度快照：afterEach 全局断言只看本测试增量，
// 避免前序测试（如 08-errors 的预期错误）残留条目污染后续所有测试。
let initialStreamLen = 0;

/** 读取页面内 __E2E_LOG_STREAM（T3b 零延迟通道；必须 fn 形式——WebKit 的
 *  executeScript 字符串形式无 return 包装，返回 null（实测）） */
async function readStream(): Promise<Array<{ level?: string; code?: string; message?: string }>> {
  const v = await page.evaluate<unknown>(() =>
    (window as unknown as { __E2E_LOG_STREAM?: Array<{ level?: string; code?: string; message?: string }> }).__E2E_LOG_STREAM ?? []).catch(() => null);
  return Array.isArray(v) ? (v as Array<{ level?: string; code?: string; message?: string }>) : [];
}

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
  // 重置预期错误标志（spec 的 beforeEach 在其后设置；fixture 的 afterEach
  // 在 spec 的 afterEach 之后运行——若 spec 提前清除标志，豁免会失效）
  delete (globalThis as Record<string, unknown>).__EXPECT_ERRORS;
  // 三件套 1：全装配（M1-M9）
  watchdog = await armFullWatchdog(page);
  timeoutHandle = setTimeout(() => watchdog?.forceTerminate({
    monitor: 'M3', level: 'TIMEOUT', message: 'Test exceeded 60s timeout',
  }), 60_000);
  watchdog.onTerminate((reason) => console.error(`🚨 WATCHDOG: [${reason.monitor}] ${reason.level} — ${reason.message}`));
  initialStreamLen = await readStream().then((s) => s.length).catch(() => 0);
}, 120_000);

afterEach(async () => {
  // 三件套 2：afterEach 全局断言（AND，spec §12.5）—— 只看本测试增量。
  // 清理放 finally：12-watchdog-self 的 it.fails 强制执行测试依赖"未豁免时抛错"，
  // 但 watchdogs/超时句柄必须在任何路径下对称拆除（避免泄漏到后续测试）。
  let andFailure: string | null = null;
  try {
    const all = await readStream();
    const stream = all.slice(initialStreamLen);
    const errors = stream.filter((e) => e.level === 'error' && e.code !== 'invoke_error_expected');
    const degraded = stream.filter((e) => e.code === 'degraded');
    const alerts = watchdog?.getDegradationAlerts() ?? [];
    const failures: string[] = [];
    if (errors.length > 0) failures.push(`error 级日志 ${errors.length} 条: ${JSON.stringify(errors.slice(-3))}`);
    if (degraded.length > 0) failures.push(`degraded 日志 ${degraded.length} 条`);
    if (alerts.length > 0) failures.push(`监控告警: ${alerts.map((a) => a.message).join('; ')}`);
    if (failures.length > 0 && !isExpectErrors()) {
      andFailure = `GLOBAL ASSERT FAILED (AND): ${failures.join(' | ')}`;
    }
  } finally {
    // 三件套 3：清理（任何路径）
    delete (globalThis as Record<string, unknown>).__EXPECT_ERRORS;
    if (timeoutHandle) { clearTimeout(timeoutHandle); timeoutHandle = null; }
    const wd = watchdog;
    watchdog = null;
    if (wd) await disarmFullWatchdog(wd, page);
  }
  if (andFailure) throw new Error(andFailure);
});

// —— spec 断言出口（webdriver/expect.ts 薄封装）——
export { expectVisible, expectNotVisible, expectCount, expectText, expectPoll } from '../webdriver/expect';
