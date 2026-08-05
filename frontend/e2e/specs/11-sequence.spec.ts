// frontend/e2e/specs/11-sequence.spec.ts — 动态序列（seed 固定可复现）。
// brief（playwright 语法）适配说明（迁移至 vitest + WebDriver）：
//  - composer.runRandomSequence 现支持 selectFirst（每轮导入后选中第一张图——
//    pipeline_execute 需要 active_file，否则后端返回 no_active_file；见 composer.ts）
//  - 每轮用增量流窗口（prevEnd → now）做链断言：三轮窗口全部严格——第 0 轮
//    prevEnd 为本测试起点（test 开头快照，排除前序 spec 条目），其后每轮在批次
//    断言后推进 prevEnd；逐轮证据由三轮各自独立保证
//  - 批次数目动态取库中全部文件（sendToBatch 全选语义——库随轮次累积，非单调不适用
//    固定 count；batch-stat-completed 单调递增 → waitForBatchDone 轮询成立）
import { describe, it, expect } from 'vitest';
import { page, expectPoll } from '../helpers/session';
import { runRandomSequence } from '../sequences/composer';
import { sendToBatch, waitForBatchDone } from '../actions/batch';
import { clearPipelineGraph } from '../actions';
import { expectLogChain, expectNoLogEntry } from '../actions/asserts';

interface StreamEntry { code?: string; level?: string; batchId?: string; }

const stream = () => page.evaluate(() =>
  (window as unknown as { __E2E_LOG_STREAM?: StreamEntry[] }).__E2E_LOG_STREAM ?? []);
const streamLen = async () => (await stream()).length;

/** 等待日志链在增量窗口 [from, …) 内出现（execute 为后台渲染，条目异步到达） */
async function expectLogChainEventually(
  steps: { code: string; level?: string }[],
  from: number,
  timeoutMs: number,
): Promise<void> {
  await expectPoll(
    async () => { await expectLogChain(page, steps, from); return true; },
    (ok) => ok === true,
    timeoutMs,
  );
}

describe('11: 动态序列（seed 固定可复现）', () => {
  it('3 轮随机算子组合 × 文件子集，每轮指纹全命中', async () => {
    // 审计 F25：清空 DAG（跨 spec 残留节点会污染执行/批处理图，evaluate_error）
    await clearPipelineGraph(page);
    // 上一轮批次结束点（第 0 轮 = 本测试起点）
    let prevEnd = await streamLen();
    const testStart = prevEnd; // 审计 F25：全流 degraded 检查的窗口起点
    await runRandomSequence(page, {
      seed: 20260731,
      rounds: 3,
      opPool: ['image.exposure', 'image.contrast', 'image.levels', 'image.tone_curve'],
      fileIndices: [0, 1, 2],
      selectFirst: true,
      pipelineSteps: [{
        name: 'chain-assert',
        run: async () => {
          // 本轮执行窗口 = 上一轮批次结束 → 现在（本轮导入/加节点/执行）。
          // 三轮窗口全部严格：第 0 轮 prevEnd 为本测试起点（排除前序 spec 条目），
          // 其后每轮在批次断言后推进 prevEnd——逐轮证据由三轮各自独立保证。
          await expectLogChainEventually([
            { code: 'decode_done', level: 'info' },
            { code: 'op_process', level: 'info' },
            { code: 'evaluate_done', level: 'info' },
            { code: 'encode_done', level: 'info' },
            { code: 'write_done', level: 'info' },
            { code: 'preview_rendered', level: 'info' },
          ], prevEnd, 20_000);
        },
      }],
      batchSteps: [{
        name: 'batch-assert',
        timeoutMs: 60_000,
        run: async (p) => {
          // 批处理全选语义：动态取库中全部文件数
          const n = await p.evaluate(() =>
            (window as unknown as {
              __stores?: { useAppStore?: { getState: () => { files: unknown[] } } };
            }).__stores?.useAppStore?.getState().files.length ?? 0);
          const b0 = await streamLen();
          await sendToBatch(p, n);
          await waitForBatchDone(p, n);
          // 本批窗口：batch_started → batch_completed 有序 + 每文件指纹 + 无降级。
          // 条目经日志桥/进度事件双通道异步投递（main.rs 两个独立 drain 游标——
          // 可能迟到或重复）→ 计数用轮询而非一次性快照
          await expectLogChainEventually([
            { code: 'batch_started', level: 'info' },
            { code: 'batch_completed', level: 'info' },
          ], b0, 15_000);
          const counts = await expectPoll(
            async () => {
              const win = (await stream()).slice(b0);
              const count = (code: string) => win.filter((e) => e.code === code).length;
              // 审计 F25：批次指纹需归因到批次——批处理路径的 write_done 携带
              // batchId（batch.rs log_cb，F13-8），而 pipeline_execute 路径的
              // write_done 无 batchId；窗口混入 execute 迟到条目时
              // batchWrites 计数不会被抬高（只认 batchId 条目）。
              const batchWrites = win.filter((e) => e.code === 'write_done' && e.batchId).length;
              return {
                decode: count('decode_done'),
                op: count('op_process'),
                encode: count('encode_done'),
                write: count('write_done'),
                batchWrites,
                degraded: win.some((e) => e.code === 'degraded'),
              };
            },
            // 批次每文件指纹 = decode_done → op_process → encode_done → write_done
            //（write_done 为 F4 修复：BatchTask 逐文件写盘后发射；batchWrites
            //  要求逐文件 write_done 均带 batchId——批次归因证据）
            (c) => c.decode >= n && c.op >= n && c.encode >= n && c.write >= n && c.batchWrites >= n,
            15_000,
          );
          expect(counts.degraded).toBe(false);
          // 推进逐轮窗口
          prevEnd = await streamLen();
        },
      }],
    });
    // CP12 等价：本测试窗口无 degraded（审计 F25：from 窗口排除前序 spec 条目）
    await expectNoLogEntry(page, 'degraded', testStart);
  }, 120_000);
});
