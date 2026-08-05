// frontend/e2e/helpers/session.ts — vitest fixture 三件套（替代 Playwright helpers/app.ts）：
//   1. 会话：beforeAll 建立单例 WebDriver 会话（createTauriSession，30s 重试 =
//      应用就绪信号，审计 F26），afterAll 关闭
//   2. 全装配：beforeEach armFullWatchdog(M1-M9) + 120s harness 超时
//      （HARNESS_TIMEOUT 标记，不计告警失败——与 vitest testTimeout 重复）
//   3. afterEach 全局断言（AND，spec §12.5）：error 日志 / degraded 日志 /
//      全部监控告警类型（审计 F26：TIMEOUT/CRITICAL/ERROR/ANOMALY/WARN 均判失败，
//      不再只收 DEGRADATION）——预期错误测试经 __EXPECT_ERRORS 全局标记豁免
//      （与 LogMonitor 的 invoke_error_expected 约定一致）；随后对称拆除
//      （clearTimeout + disarm）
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
  // 审计 F26：应用就绪信号 = WebDriver 会话 attach 成功（tauri-driver 已由
  // global-setup 的 :4444 TCP 探测确认；应用 attach 需轮询重试——global-setup
  // 无固定睡眠，此处以真实会话建立作为就绪判定）。
  let lastErr: unknown = null;
  for (let attempt = 0; attempt < 15; attempt++) {
    try {
      page = await createTauriSession();
      return;
    } catch (err) {
      lastErr = err;
      await new Promise((r) => setTimeout(r, 2000));
    }
  }
  throw new Error(`无法在 30s 内建立 tauri-driver 会话（应用未就绪）: ${String(lastErr)}`);
}, 120_000);

afterAll(async () => {
  if (page) await closeSession(page);
});

beforeEach(async () => {
  // 重置预期错误标志（spec 的 beforeEach 在其后设置；fixture 的 afterEach
  // 在 spec 的 afterEach 之后运行——若 spec 提前清除标志，豁免会失效）
  delete (globalThis as Record<string, unknown>).__EXPECT_ERRORS;
  // 审计 F26：窗口归零——每测试重置 __E2E_LOG_STREAM（T3b 通道仅 e2e 使用）。
  // 否则 useLogStore 的 MAX_STREAM=2000 截断会使历史长度快照（窗口断言起点）
  // 失效：start > 当前长度 → slice(start) 恒空 → 窗口断言假失败/假绿。
  // 重置后所有窗口断言都相对本测试起点，天然隔离跨测试残留。
  await page.evaluate(() => {
    (window as unknown as { __E2E_LOG_STREAM?: unknown[] }).__E2E_LOG_STREAM = [];
  }).catch(() => { /* 页面不可用期间忽略 */ });
  // 审计 F26：清空残留 toast（toast 自动消失需 8s，跨测试滞留会被 M9 误判为
  // 非预期——本测试窗口内的新 toast 才是 M9 的判定对象）
  await page.evaluate(() => {
    const w = window as unknown as {
      __stores?: { useToastStore?: { getState: () => { toasts: Array<{ id: string }>; dismissToast: (id: string) => void } } };
    };
    const s = w.__stores?.useToastStore?.getState();
    s?.toasts.forEach((t) => s.dismissToast(t.id));
  }).catch(() => { /* 页面不可用期间忽略 */ });
  // 三件套 1：全装配（M1-M9）
  watchdog = await armFullWatchdog(page);
  // 审计 F26：harness 超时置 120s（对齐最长测试 11-sequence 的 120s 声明），
  // 并打 HARNESS_TIMEOUT 标记——该超时与 vitest testTimeout 重复（vitest 已
  // 会杀死挂起测试），afterEach 不计为告警失败；composer 步骤级 M3 超时
  // （15s 默认）仍为真实告警并判失败。
  timeoutHandle = setTimeout(() => watchdog?.forceTerminate({
    monitor: 'M3', level: 'TIMEOUT', type: 'HARNESS_TIMEOUT', message: 'Test exceeded 120s harness timeout',
  }), 120_000);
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
    // 审计 F26：收集全部告警类型（TIMEOUT/CRITICAL/ERROR/ANOMALY/WARN）——
    // 真实告警不得被静默丢弃。例外：HARNESS_TIMEOUT（本 fixture 的 120s 兜底
    // 超时，与 vitest testTimeout 重复，vitest 已负责终止挂起测试）。
    const alerts = (watchdog?.getDegradationAlerts() ?? [])
      .filter((a) => a.type !== 'HARNESS_TIMEOUT');
    const failures: string[] = [];
    if (errors.length > 0) failures.push(`error 级日志 ${errors.length} 条: ${JSON.stringify(errors.slice(-3))}`);
    if (degraded.length > 0) failures.push(`degraded 日志 ${degraded.length} 条`);
    if (alerts.length > 0) failures.push(`监控告警: ${alerts.map((a) => `[${a.monitor}] ${a.level} ${a.message}`).join('; ')}`);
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
