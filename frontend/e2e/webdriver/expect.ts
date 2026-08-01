// frontend/e2e/webdriver/expect.ts — 最小断言助手（Playwright expect 子集的轮询实现）。
// 对应 spec 使用的子集：toBeVisible({timeout}) / toHaveCount(n,{timeout}) /
// toContainText / toHaveText / expect.poll —— 全部为显式轮询（200ms 间隔），
// 超时抛错并附最后观测值（与 Playwright auto-wait 语义对齐，见 adapter.ts 头注）。
import type { E2EPage } from './adapter';

const sleep = (ms: number) => new Promise<void>((r) => setTimeout(r, ms));

async function pollUntil<T>(
  fn: () => Promise<T> | T,
  predicate: (v: T) => boolean,
  timeoutMs: number,
  label: string,
): Promise<T> {
  const deadline = Date.now() + timeoutMs;
  let last: T | undefined;
  let lastError: unknown;
  while (Date.now() < deadline) {
    try {
      last = await fn();
      lastError = undefined;
      if (predicate(last)) return last;
    } catch (err) {
      lastError = err;
    }
    await sleep(200);
  }
  const lastStr = (() => {
    try { return JSON.stringify(last); } catch { return String(last); }
  })();
  throw new Error(
    `${label} 超时（${timeoutMs}ms）；最后值: ${lastStr}${lastError ? `；最后错误: ${lastError}` : ''}`,
  );
}

/** 元素可见（存在 + displayed）；超时抛错。 */
export async function expectVisible(page: E2EPage, sel: string, timeoutMs = 5_000): Promise<void> {
  await page.locator(sel).waitForVisible(timeoutMs);
}

/** 元素不可见（不存在或隐藏）；超时抛错。 */
export async function expectNotVisible(page: E2EPage, sel: string, timeoutMs = 5_000): Promise<void> {
  await pollUntil(() => page.locator(sel).isVisible(), (v) => !v, timeoutMs, `期望不可见: ${sel}`);
}

/** 命中数等于 n；超时抛错。 */
export async function expectCount(page: E2EPage, sel: string, n: number, timeoutMs = 5_000): Promise<void> {
  await page.locator(sel).waitForCount(n, timeoutMs);
}

/**
 * 文本断言：string → textContent 包含（对应 toContainText）；RegExp → test（对应 toHaveText 的 regex 用法）。
 * 超时抛错并附最后文本。
 */
export async function expectText(
  page: E2EPage,
  sel: string,
  text: string | RegExp,
  timeoutMs = 5_000,
): Promise<void> {
  await pollUntil(
    () => page.locator(sel).text().catch(() => ''),
    (t) => (typeof text === 'string' ? t.includes(text) : text.test(t)),
    timeoutMs,
    `期望文本${typeof text === 'string' ? `包含 "${text}"` : `匹配 ${text}`}: ${sel}`,
  );
}

/** 轮询 fn 直到 predicate 为真；超时抛错（含最后值）。对应 Playwright expect.poll。 */
export async function expectPoll<T>(
  fn: () => Promise<T> | T,
  predicate: (v: T) => boolean,
  timeoutMs: number,
): Promise<T> {
  return pollUntil(fn, predicate, timeoutMs, 'expectPoll');
}
