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

    // 审计 F26：记录全部告警类型（TIMEOUT/CRITICAL/ERROR/ANOMALY/WARN），
    // 不再只收 DEGRADATION——非 DEGRADATION 告警不得被静默丢弃
    // （session afterEach 依据此列表判失败）。
    this.degradationAlerts.push(reason);

    // 停止各监控轮询（terminate 即终止监控）
    for (const m of this.monitors) {
      try { await m.stop(); } catch { /* 幂等忽略 */ }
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
    // 审计 F26：旧实现依赖 preview img 的 data-hash 属性（产品端不存在）。
    // 改为真实可观测信号：preview-img 存在且 src 非空 + 图片真实解码
    // （naturalWidth > 0——与 10-backend-real FP4 同一观测面）。
    return this.page.evaluate((sel: string) => {
      const img = document.querySelector(sel) as HTMLImageElement | null;
      return img !== null && !!img.src && img.naturalWidth > 0;
    }, selector);
  }

  async expectNoConsoleErrors(): Promise<boolean> {
    // 审计 F26：旧实现恒 true（stub）。改为真实检测结果——查本次装配的
    // ConsoleMonitor 捕获（页面 console 钩子 → 流 → M1 游标，真实通道）。
    const cm = this.monitors.find((m): m is ConsoleMonitor => m instanceof ConsoleMonitor);
    return cm ? !cm.hasConsoleErrors() : true;
  }

  async expectSliderUpdatesPreview(
    sliderSelector: string,
    previewSelector: string,
    value: string
  ): Promise<boolean> {
    // 审计 F26：旧实现比对 data-hash（属性不存在→假绿/必败）。改为真实可观测
    // 信号：预览重渲染证据 = 流内新出现 preview_rendered 日志（后端渲染完成后
    // 经日志桥发射，commands/pipeline.rs）——先快照流起点，再改参数，等窗口内
    // 出现 preview_rendered 且 preview img 真实解码。
    const beforeLen = await this.page.evaluate(() =>
      (window as unknown as { __E2E_LOG_STREAM?: unknown[] }).__E2E_LOG_STREAM?.length ?? 0);

    await this.page.fill(sliderSelector, value);

    try {
      await this.page.waitForFunction(
        (args: [number, string]) => {
          const [from, sel] = args;
          const s = (window as unknown as { __E2E_LOG_STREAM?: Array<{ code?: string }> }).__E2E_LOG_STREAM ?? [];
          const rendered = s.slice(from).some((e) => e.code === 'preview_rendered');
          const img = document.querySelector(sel) as HTMLImageElement | null;
          return rendered && img !== null && img.naturalWidth > 0;
        },
        [beforeLen, previewSelector] as never,
        { timeout: 5000 }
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
