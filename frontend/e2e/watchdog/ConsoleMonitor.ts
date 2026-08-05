import type { E2EPage as Page } from '../webdriver/adapter';
import { BaseMonitor } from './base';

export interface LogEntry {
  type: string;
  text: string;
  time: number;
  stack?: string;
}

/**
 * M1：console.error 实时监控。
 * 审计 F26：WebDriver 适配层 page.on('console') 为 no-op（无事件订阅通道），
 * 旧实现永不触发。改为真实可达通道：
 *  - start 时向页面注入一次性 console 钩子（window.__imgcore_console_hooked 防重复
 *    注入）——包装 console.error/console.warn，把 {type, text, stack} 以
 *    code='console_error'/'console_warn'、level='warn' 的 LogEntry 形状写入
 *    __E2E_LOG_STREAM（零延迟通道，与 useLogStore 同通道）；
 *  - 监控器以游标轮询该流，捕获 console_error 条目 → M1 ERROR 触发；
 *    测试经 __EXPECT_ERRORS 声明预期错误时豁免（ApiClient 失败路径本身会
 *    console.error，见 api/client.ts——与 afterEach 全局 AND 的豁免语义一致）；
 *  - console 条目以 level='warn' 入流：error 级语义由 M1 专职判定，
 *    避免与 afterEach 的 error 级 AND 双重计罚（预期豁免语义不叠加）；
 *  - expectNoConsoleErrors（Watchdog 断言助手）经 hasConsoleErrors() 读真实捕获。
 */
export class ConsoleMonitor extends BaseMonitor {
  private static buffer: LogEntry[] = [];
  private cursor = 0;
  private hasErrors = false;
  private timer: ReturnType<typeof setInterval> | null = null;

  private static isExpectErrors(): boolean {
    return Boolean((globalThis as Record<string, unknown>).__EXPECT_ERRORS);
  }

  async start(page: Page) {
    // 一次性注入页面 console 钩子（幂等：已注入则跳过）
    await page.evaluate(() => {
      const w = window as unknown as Record<string, unknown>;
      if (w.__imgcore_console_hooked) return;
      w.__imgcore_console_hooked = true;
      const push = (type: string, args: unknown[]) => {
        const text = args.map((a) => {
          try {
            if (a instanceof Error) return `[Error] ${a.message}`;
            return typeof a === 'string' ? a : JSON.stringify(a);
          } catch { return String(a); }
        }).join(' ');
        const stream = (w.__E2E_LOG_STREAM as Array<Record<string, unknown>> | undefined);
        if (!Array.isArray(stream)) return;
        stream.push({
          ts: Date.now(), source: 'frontend', level: 'warn',
          code: type === 'error' ? 'console_error' : 'console_warn',
          message: text,
        });
      };
      const origError = console.error.bind(console);
      const origWarn = console.warn.bind(console);
      console.error = (...args: unknown[]) => { push('error', args); origError(...args); };
      console.warn = (...args: unknown[]) => { push('warn', args); origWarn(...args); };
    }).catch(() => { /* 页面不可用期间忽略 */ });

    // 游标轮询流中的 console 条目
    // 起点对齐：先取当前流长度作为游标（审计 F26——不扫历史条目，
    // 前序测试的 console_error 不得触发本测试的 M1）
    this.cursor = await page.evaluate(() =>
      (window as unknown as { __E2E_LOG_STREAM?: unknown[] }).__E2E_LOG_STREAM?.length ?? 0).catch(() => 0);
    this.timer = setInterval(async () => {
      try {
        const stream: Array<{ code?: string; message?: string }> = await page.evaluate(() =>
          (window as unknown as { __E2E_LOG_STREAM?: Array<{ code?: string; message?: string }> }).__E2E_LOG_STREAM ?? []);
        for (let i = this.cursor; i < stream.length; i++) {
          const e = stream[i];
          if (e.code !== 'console_error' && e.code !== 'console_warn') continue;
          const entry: LogEntry = { type: e.code, text: e.message ?? '', time: Date.now() };
          ConsoleMonitor.buffer.push(entry);
          if (ConsoleMonitor.buffer.length > 500) ConsoleMonitor.buffer.shift();
          if (e.code === 'console_error') {
            this.hasErrors = true;
            if (!ConsoleMonitor.isExpectErrors()) {
              this.trigger({
                monitor: 'M1', level: 'ERROR',
                message: `console.error: ${entry.text}`,
              });
            }
          }
        }
        this.cursor = stream.length;
      } catch { /* skip */ }
    }, 500);
  }

  async stop() { if (this.timer) clearInterval(this.timer); }

  /** 自 start 以来是否捕获到 console.error（expectNoConsoleErrors 的真实数据源） */
  hasConsoleErrors(): boolean { return this.hasErrors; }

  static getBuffer(): LogEntry[] {
    return [...ConsoleMonitor.buffer];
  }
}
