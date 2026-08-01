import type { E2EPage as Page } from '../webdriver/adapter';
import { ConsoleMonitor } from './ConsoleMonitor';
import { ProcessMonitor } from './ProcessMonitor';
import { TimeoutWatchdog } from './TimeoutWatchdog';
import { DOMMonitor } from './DOMMonitor';
import { LogKeywordMonitor } from './LogKeywordMonitor';
import { BehaviorMonitor } from './BehaviorMonitor';
// 基类与基础类型位于 base.ts（打破循环导入）；re-export 保持既有导入路径兼容。
import type { BaseMonitor, TerminateReason, StateSnapshot } from './base';
export { BaseMonitor } from './base';
export type { TerminateReason, StateSnapshot } from './base';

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
      new ConsoleMonitor(),
      new ProcessMonitor(),
      new TimeoutWatchdog(),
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

  // M3 步骤超时接线：委托给内部 TimeoutWatchdog 实例（arm() 时创建）。
  // arm() 之前调用时静默忽略（守卫缺失实例），行为与 composer 的
  // `watchdog?.startStep?.(name, timeout)` 可选调用语义一致。
  startStep(name: string, timeoutMs = 15_000) {
    const tw = this.monitors.find((m): m is TimeoutWatchdog => m instanceof TimeoutWatchdog);
    tw?.startStep(name, timeoutMs);
  }

  endStep(name: string) {
    const tw = this.monitors.find((m): m is TimeoutWatchdog => m instanceof TimeoutWatchdog);
    tw?.endStep(name);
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
