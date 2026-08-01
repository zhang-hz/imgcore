// frontend/e2e/monitors/EventStallMonitor.ts
import type { E2EPage as Page } from '../webdriver/adapter';
import { BaseMonitor } from '../watchdog/Watchdog';

/**
 * M8：batch_progress 推进停滞检测（running 状态 done 值 stallMs 未变 → TIMEOUT）。
 * 说明：偏离 brief 示例的一处实现修正——停滞计时只在 done 变化时重置，
 * 否则每秒轮询会不断刷新计时导致永不触发；事件非 running 时重置状态（跳过）。
 */
export class EventStallMonitor extends BaseMonitor {
  private lastSeen: { done: number; ts: number } | null = null;
  private timer: ReturnType<typeof setInterval> | null = null;
  constructor(private opts: { stallMs?: number } = {}) { super(); }
  async start(page: Page) {
    this.timer = setInterval(async () => {
      try {
        const stream: any[] = await page.evaluate(() => (window as any).__E2E_LOG_STREAM ?? []);
        const progressEvents = stream.filter((e) => e.kind === 'batch_progress' || e.code?.startsWith('batch_'));
        const latest = progressEvents[progressEvents.length - 1];
        if (latest?.kind === 'batch_progress' && latest.state === 'running') {
          const now = Date.now();
          if (this.lastSeen && this.lastSeen.done === latest.done) {
            if (now - this.lastSeen.ts > (this.opts.stallMs ?? 10_000)) {
              this.trigger({ monitor: 'M8', level: 'TIMEOUT', type: 'STALL',
                message: `batch progress stalled at done=${latest.done}` });
            }
          } else {
            this.lastSeen = { done: latest.done, ts: now };
          }
        } else {
          // 非 running（未开始/已完成/无事件）→ 重置停滞基线
          this.lastSeen = null;
        }
      } catch { /* skip */ }
    }, 1000);
  }
  async stop() { if (this.timer) clearInterval(this.timer); }
}
