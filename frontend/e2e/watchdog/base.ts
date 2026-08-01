// frontend/e2e/watchdog/base.ts — 基础类型与抽象监视器基类。
// 与 Watchdog.ts 分离以打破 Watchdog ↔ 子监视器的循环导入（ESM 加载时
// `Cannot access 'BaseMonitor' before initialization`）。
// 所有公共 API 名称/行为与拆分前完全一致（Watchdog.ts 同时 re-export 以保持
// `import { BaseMonitor } from '../watchdog/Watchdog'` 的既有调用方兼容）。
import type { E2EPage as Page } from '../webdriver/adapter';

export interface TerminateReason {
  monitor: string;
  level: 'CRITICAL' | 'ERROR' | 'TIMEOUT' | 'ANOMALY' | 'WARN';
  type?: string;
  message: string;
  context?: Record<string, unknown>;
}

export interface StateSnapshot {
  digest: string;
  visibleCount: number;
  interactiveCount: number;
  mode: string | null;
}

export abstract class BaseMonitor {
  protected triggered = false;
  protected reason: TerminateReason | null = null;

  abstract start(page: Page): Promise<void>;
  abstract stop(): Promise<void>;

  isTriggered(): boolean { return this.triggered; }
  getReason(): TerminateReason {
    if (!this.reason) throw new Error('Monitor triggered but no reason set');
    return this.reason;
  }

  protected trigger(reason: TerminateReason) {
    this.triggered = true;
    this.reason = reason;
  }
}
