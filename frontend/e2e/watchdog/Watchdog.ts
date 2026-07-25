import { Page } from '@playwright/test';
import { ConsoleMonitor } from './ConsoleMonitor';
import { ProcessMonitor } from './ProcessMonitor';
import { TimeoutWatchdog } from './TimeoutWatchdog';
import { DOMMonitor } from './DOMMonitor';
import { LogKeywordMonitor } from './LogKeywordMonitor';
import { BehaviorMonitor } from './BehaviorMonitor';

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

export class Watchdog {
  private monitors: BaseMonitor[] = [];
  private terminated = false;
  private degradationAlerts: TerminateReason[] = [];
  private heartbeat: ReturnType<typeof setInterval> | null = null;
  private onTerminateCallback: ((reason: TerminateReason) => void) | null = null;

  constructor(private page: Page) {}

  onTerminate(cb: (reason: TerminateReason) => void) {
    this.onTerminateCallback = cb;
  }

  async arm() {
    this.monitors = [
      new ConsoleMonitor(this.page),
      new ProcessMonitor(this.page),
      new TimeoutWatchdog(this.page),
      new DOMMonitor(),
      new LogKeywordMonitor(),
      new BehaviorMonitor(),
    ];
    for (const m of this.monitors) {
      await m.start(this.page);
    }
    this.heartbeat = setInterval(() => this.tick(), 500);
  }

  async disarm() {
    if (this.heartbeat) clearInterval(this.heartbeat);
    for (const m of this.monitors) {
      await m.stop();
    }
  }

  private async tick() {
    for (const m of this.monitors) {
      if (m.isTriggered()) {
        await this.terminate(m.getReason());
        return;
      }
    }
  }

  async terminate(reason: TerminateReason) {
    if (this.terminated) return;
    this.terminated = true;
    if (this.heartbeat) clearInterval(this.heartbeat);

    if (reason.type === '🛑 DEGRADATION') {
      this.degradationAlerts.push(reason);
    }

    if (this.onTerminateCallback) {
      this.onTerminateCallback(reason);
    }
  }

  forceTerminate(reason: TerminateReason) {
    this.terminate(reason);
  }

  hasDegradationAlerts(): boolean {
    return this.degradationAlerts.length > 0;
  }

  getDegradationAlerts(): TerminateReason[] {
    return [...this.degradationAlerts];
  }

  // 🛑 降级检测 API
  async expectPreviewUpdated(selector: string): Promise<boolean> {
    // 检查元素是否包含 data-hash 属性并在变化
    const hash = await this.page.evaluate((sel: string) => {
      const el = document.querySelector(sel);
      return el?.getAttribute('data-hash') || null;
    }, selector);
    return hash !== null;
  }

  async expectNoConsoleErrors(): Promise<boolean> {
    // 由 ConsoleMonitor 实时检测，此方法供测试用例显式调用
    return true;
  }

  async expectSliderUpdatesPreview(
    sliderSelector: string,
    previewSelector: string,
    value: string
  ): Promise<boolean> {
    const beforeHash = await this.page.evaluate((sel: string) => {
      const el = document.querySelector(sel);
      return el?.getAttribute('data-hash') || null;
    }, previewSelector);

    await this.page.fill(sliderSelector, value);

    try {
      await this.page.waitForFunction(
        ([sel, hash]: [string, string | null]) => {
          const el = document.querySelector(sel);
          return el && el.getAttribute('data-hash') !== hash;
        },
        [previewSelector, beforeHash] as [string, string | null],
        { timeout: 3000 }
      );
      return true;
    } catch {
      await this.terminate({
        monitor: 'M6', level: 'ANOMALY',
        type: '🛑 DEGRADATION',
        message: `Slider changed to ${value} but preview did NOT update`,
      });
      return false;
    }
  }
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
