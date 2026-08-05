import type { E2EPage as Page } from '../webdriver/adapter';
import { BaseMonitor, TerminateReason } from './base';

interface KeywordRule {
  pattern: RegExp;
  level: TerminateReason['level'];
  label: string;
}

const DEFAULT_RULES: KeywordRule[] = [
  { pattern: /\bpanic\b/i,              level: 'CRITICAL', label: 'Rust panic' },
  { pattern: /\bunreachable\b/i,        level: 'CRITICAL', label: 'Unreachable code' },
  { pattern: /\babort\b/i,              level: 'CRITICAL', label: 'Abort' },
  { pattern: /\bOOM\b|\bout of memory\b/i, level: 'CRITICAL', label: 'Out of memory' },
  { pattern: /\binvoke failed\b/i,      level: 'ERROR',    label: 'Invoke failed' },
  { pattern: /\btimed out\b/i,          level: 'TIMEOUT',  label: 'Operation timeout' },
  { pattern: /\bpermission denied\b/i,  level: 'ERROR',    label: 'Permission denied' },
];

/**
 * M5：日志关键字监控（Rust panic / abort / OOM / invoke failed / timeout…）。
 * 审计 F26：旧实现经 page.on('console') 订阅——WebDriver 适配层 on() 为 no-op，
 * 死监控。改为真实可达通道：游标轮询 __E2E_LOG_STREAM（与 M7 LogMonitor 同模式，
 * 起点对齐当前流长度，不扫历史条目），对后端日志消息做关键字匹配。
 * 豁免语义：CRITICAL 规则（panic/unreachable/abort/OOM）恒生效；软规则
 * （invoke failed/timed out/permission denied）在测试声明预期错误
 * （__EXPECT_ERRORS）时豁免——错误测试的 invoke_error 消息可能含 "invoke failed"。
 */
export class LogKeywordMonitor extends BaseMonitor {
  private rules: KeywordRule[] = DEFAULT_RULES;
  private cursor = 0;
  private timer: ReturnType<typeof setInterval> | null = null;

  constructor(rules?: KeywordRule[]) {
    super();
    if (rules) this.rules = rules;
  }

  async start(page: Page) {
    this.cursor = await page.evaluate(() =>
      (window as unknown as { __E2E_LOG_STREAM?: unknown[] }).__E2E_LOG_STREAM?.length ?? 0).catch(() => 0);
    this.timer = setInterval(async () => {
      try {
        const stream: Array<{ code?: string; message?: string }> = await page.evaluate(() =>
          (window as unknown as { __E2E_LOG_STREAM?: Array<{ code?: string; message?: string }> }).__E2E_LOG_STREAM ?? []);
        const expectErrors = Boolean((globalThis as Record<string, unknown>).__EXPECT_ERRORS);
        for (let i = this.cursor; i < stream.length; i++) {
          const e = stream[i];
          const text = `${e.code ?? ''} ${e.message ?? ''}`;
          for (const rule of this.rules) {
            if (rule.pattern.test(text)) {
              if (expectErrors && rule.level !== 'CRITICAL') continue; // 预期错误豁免软规则
              this.trigger({
                monitor: 'M5', level: rule.level,
                message: `[${rule.label}] ${text}`,
              });
              this.cursor = stream.length;
              return;
            }
          }
        }
        this.cursor = stream.length;
      } catch { /* skip */ }
    }, 500);
  }

  async stop() { if (this.timer) clearInterval(this.timer); }
}
