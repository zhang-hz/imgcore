// frontend/e2e/specs/00-smoke.spec.ts — 迁移门禁冒烟测试（vitest + selenium-webdriver + tauri-driver）：
//   1. 连接已启动应用（global-setup 从 zip 解压启动），断言真实 titlebar 可见
//   2. 断言 __E2E_LOG_STREAM 已填充（前端 useLogStore 零延迟通道）
//   3. 断言后端响应：流中出现 invoke_ok（App 启动即 pingBackend → system_ping → invoke_ok；
//      IPC 契约修复 fb4ad2c 后真实生效）
//   4. 探测真实 DOM testid（记录于报告：spec 假设的 testid 与真实 DOM 存在差异，
//      如 toast-item 而非 error-toast）
import { describe, expect, it } from 'vitest';
import { page, expectPoll, expectVisible } from '../helpers/session';
import { SEL } from '../selectors';

describe('00-smoke: WebDriver adapter vs tauri-driver', () => {
  it('attaches to the running app and renders the titlebar', async () => {
    await expectVisible(page, SEL.titlebar, 15_000);
  });

  it('__E2E_LOG_STREAM is populated', async () => {
    await expectPoll(
      () => page.evaluate(() => (window as unknown as { __E2E_LOG_STREAM?: unknown[] }).__E2E_LOG_STREAM ?? []),
      (s) => Array.isArray(s) && s.length > 0,
      15_000,
    );
  });

  it('backend responds: invoke_ok entries present in log stream', async () => {
    const entries = await expectPoll(
      () => page.evaluate(() =>
        (window as unknown as { __E2E_LOG_STREAM?: Array<{ code?: string; level?: string; message?: string }> })
          .__E2E_LOG_STREAM ?? []),
      (s) => s.some((e) => e.code === 'invoke_ok'),
      15_000,
    );
    const okEntries = entries.filter((e) => e.code === 'invoke_ok');
    console.log('[SMOKE] invoke_ok entries:', JSON.stringify(okEntries.slice(-3)));
  });

  it('probes real DOM testids (reports actual vs spec assumptions)', async () => {
    const testids = await page.evaluate(() =>
      Array.from(document.querySelectorAll('[data-testid]')).map((el) => el.getAttribute('data-testid') ?? ''));
    const unique = [...new Set(testids)].sort();
    expect(unique.length).toBeGreaterThan(0);
    expect(unique).toContain('titlebar');
    console.log('[SMOKE] REAL TESTIDS:', JSON.stringify(unique));
  });
});
