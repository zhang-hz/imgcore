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

export class LogKeywordMonitor extends BaseMonitor {
  private rules: KeywordRule[] = DEFAULT_RULES;

  constructor(rules?: KeywordRule[]) {
    super();
    if (rules) this.rules = rules;
  }

  async start(page: Page) {
    // 监听 console 日志匹配关键字
    const handler = (msg: { text: () => string }) => {
      const text = msg.text();
      for (const rule of this.rules) {
        if (rule.pattern.test(text)) {
          this.trigger({
            monitor: 'M5', level: rule.level,
            message: `[${rule.label}] ${text}`,
          });
          return;
        }
      }
    };
    page.on('console', handler);
  }

  async stop() {}
}
