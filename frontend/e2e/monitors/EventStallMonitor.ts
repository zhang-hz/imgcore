// frontend/e2e/monitors/EventStallMonitor.ts
import type { E2EPage as Page } from '../webdriver/adapter';
import { BaseMonitor } from '../watchdog/Watchdog';

/**
 * M8：批处理推进停滞检测（TIMEOUT）。
 * 审计 F26：旧实现读 `e.kind === 'batch_progress'`——真实 __E2E_LOG_STREAM 只含
 * LogEntry（{ts, source, level, code, message, batchId?…}，无 kind/state/done 字段），
 * 该分支永不命中，监控永不触发。按真实流格式重写：
 *  - 批处理运行中 = 流内最后 `batch_started` 出现在最后 `batch_completed`/
 *    `batch_cancelled` 之后（code 前缀 batch_ 的条目族）；
 *  - 推进证据 = 运行期间新到达的批次指纹条目（decode_done/op_process/encode_done/
 *    write_done，按出现计数推进）——stallMs 内无新推进且批仍在运行 → STALL；
 *  - 批结束/未开始 → 重置停滞基线。
 * 与自测（12-watchdog-self M8）同契约：注入真实形状条目（code 前缀 batch_）。
 */
export class EventStallMonitor extends BaseMonitor {
  private timer: ReturnType<typeof setInterval> | null = null;
  private cursor = 0;
  private lastProgressTs: number | null = null;
  private lastProgressCount = 0;
  private batchRunning = false;

  constructor(private opts: { stallMs?: number } = {}) { super(); }

  /** 批次指纹推进码（出现即视为批处理进度推进） */
  private static readonly PROGRESS_CODES = new Set([
    'decode_done', 'op_process', 'encode_done', 'write_done',
  ]);

  private static isBatchTerminal(code: string): boolean {
    return code === 'batch_completed' || code === 'batch_cancelled';
  }

  async start(page: Page) {
    // 起点对齐：游标从当前流长度开始（审计 F26——前序测试的批次条目
    // 不得影响本测试的停滞判定）
    this.cursor = await page.evaluate(() =>
      (window as unknown as { __E2E_LOG_STREAM?: unknown[] }).__E2E_LOG_STREAM?.length ?? 0).catch(() => 0);
    this.timer = setInterval(async () => {
      try {
        const stream: Array<{ code?: string }> = await page.evaluate(() =>
          (window as unknown as { __E2E_LOG_STREAM?: Array<{ code?: string }> }).__E2E_LOG_STREAM ?? []);
        // 扫描增量窗口
        for (let i = this.cursor; i < stream.length; i++) {
          const e = stream[i];
          const code = e?.code ?? '';
          if (code === 'batch_started') this.batchRunning = true;
          else if (EventStallMonitor.isBatchTerminal(code)) this.batchRunning = false;
          if (this.batchRunning && EventStallMonitor.PROGRESS_CODES.has(code)) {
            this.lastProgressTs = Date.now();
            this.lastProgressCount += 1;
          }
        }
        this.cursor = stream.length;

        if (!this.batchRunning) {
          // 批未开始/已结束 → 重置停滞基线
          this.lastProgressTs = null;
          this.lastProgressCount = 0;
          return;
        }
        if (this.lastProgressTs === null) {
          // 已见 batch_started 但尚无推进条目：以启动观测时刻为基线
          this.lastProgressTs = Date.now();
          return;
        }
        if (Date.now() - this.lastProgressTs > (this.opts.stallMs ?? 10_000)) {
          this.trigger({
            monitor: 'M8', level: 'TIMEOUT', type: 'STALL',
            message: `batch progress stalled at ${this.lastProgressCount} fingerprint entries (no advance for ${this.opts.stallMs ?? 10_000}ms)`,
          });
          this.batchRunning = false; // 闩锁：触发后停止后续扫描
        }
      } catch { /* skip */ }
    }, 1000);
  }
  async stop() { if (this.timer) clearInterval(this.timer); }
}
