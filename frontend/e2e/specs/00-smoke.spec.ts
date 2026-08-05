// frontend/e2e/specs/00-smoke.spec.ts — 迁移门禁冒烟测试（vitest + selenium-webdriver + tauri-driver）：
//   1. 连接已启动应用（global-setup 从 zip 解压启动），断言真实 titlebar 可见
//   2. 断言 __E2E_LOG_STREAM 已填充（前端 useLogStore 零延迟通道）
//   3. 断言后端响应（审计 F25：attach 后窗口断言，不再由启动历史满足）：
//      system_ping 直调返回 OK + loadFiles（前端 ApiClient 路径）在窗口内
//      产生 invoke_ok(files_list)——前端→后端→日志桥全链路真实工作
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

  it('backend responds: live IPC within attach window', async () => {
    // 审计 F25：旧断言扫描全量流——应用启动至今的历史 invoke_ok（App 启动即
    // pingBackend）即可满足，与"attach 后仍存活"无关。改为 attach 后窗口断言：
    //  1) 直调 system_ping（__TAURI_INTERNALS__，与 App 启动 ping 同一命令）——
    //     立即返回证明后端进程存活（注意：直调绕过 ApiClient，不产生 invoke_ok）；
    //  2) 经前端 ApiClient 真实路径触发 loadFiles（files_list IPC 成功 →
    //     useLogStore 记 invoke_ok(files_list)）——窗口内出现即为 attach 后
    //     前端→后端→日志桥全链路真实工作的证据。
    const start = await page.evaluate(() =>
      (window as unknown as { __E2E_LOG_STREAM?: unknown[] }).__E2E_LOG_STREAM?.length ?? 0);
    const pingRes = await page.evaluate(async () => {
      const w = window as unknown as { __TAURI_INTERNALS__?: { invoke: (cmd: string, args: unknown) => Promise<unknown> } };
      if (!w.__TAURI_INTERNALS__) return 'NO_INTERNALS';
      try {
        await w.__TAURI_INTERNALS__.invoke('system_ping', {});
        return 'OK';
      } catch (e) {
        return `FAIL:${String(e)}`;
      }
    });
    expect(pingRes).toBe('OK');
    // 前端 ApiClient 路径（loadFiles → filesApi.list → invoke_ok(files_list)）
    const reload = await page.evaluate(async () => {
      const w = window as unknown as {
        __stores?: { useAppStore?: { getState: () => { loadFiles: () => Promise<void> } } };
      };
      const app = w.__stores?.useAppStore?.getState();
      if (!app) return 'NO_STORE';
      await app.loadFiles();
      return 'OK';
    });
    expect(reload).toBe('OK');
    const entries = await expectPoll(
      () => page.evaluate((f: number) => {
        const s = (window as unknown as { __E2E_LOG_STREAM?: Array<{ code?: string; message?: string }> })
          .__E2E_LOG_STREAM ?? [];
        return s.slice(f).filter((e) => e.code === 'invoke_ok' && e.message === 'files_list');
      }, start),
      (s: Array<{ code?: string; message?: string }>) => s.length >= 1,
      15_000,
    );
    console.log('[SMOKE] live invoke_ok(files_list) entries:', JSON.stringify(entries.slice(-3)));
  });

  it('probes real DOM testids (reports actual vs spec assumptions)', async () => {
    const testids = await page.evaluate(() =>
      Array.from(document.querySelectorAll("[data-testid]")).map((el) => el.getAttribute('data-testid') ?? ''));
    const unique = [...new Set(testids)].sort();
    expect(unique.length).toBeGreaterThan(0);
    expect(unique).toContain('titlebar');
    console.log('[SMOKE] REAL TESTIDS:', JSON.stringify(unique));
  });
});
