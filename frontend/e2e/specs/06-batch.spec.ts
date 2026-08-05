// frontend/e2e/specs/06-batch.spec.ts — A9+B4: 批处理（迁移至 vitest + WebDriver）
// 迁移说明（真实 DOM/行为）：
//  - 无 start-batch/batch-done/batch-status/batch-error 等 testid（产品差距，见 report）
//  - send-to-batch（MultiSelectBar Batch 按钮）→ useAppStore.sendToBatch → 直接启动
//    （产品修复：事件派发时机 bug，见 report）→ batch_start IPC 同步跑完
//  - 完成信号：batch-stat-completed 计数（batch_status 5s 轮询 + batch_progress 事件）
//  - 无 output-path 控件（输出目录由后端默认，cwd 相对）
import { describe, it, expect } from 'vitest';
import { page, expectVisible, expectCount, expectText, expectPoll } from '../helpers/session';
import { importFiles, clearLibrary, addNode, wireExecutablePipeline, clearPipelineGraph } from '../actions';
import { sendToBatch, waitForBatchDone } from '../actions/batch';
import { jsClick, selectValue } from '../helpers/ui';
import { SEL } from '../selectors';

describe('A9+B4: Batch processing', () => {
  it('batch mode shows queue panel', async () => {
    await jsClick(page, SEL.switchBatch);
    await expectVisible(page, SEL.batchView);
    await expectVisible(page, SEL.batchQueue);
    await expectVisible(page, SEL.batchProgress);
    await expectVisible(page, SEL.batchParams);
  });

  it('batch-start button disabled while queue is empty', async () => {
    await jsClick(page, SEL.switchBatch);
    await expectVisible(page, SEL.batchView);
    const disabled = await expectPoll(
      () => page.evaluate(() => {
        const el = document.querySelector("[data-testid=\"batch-start\"]") as HTMLButtonElement | null;
        return el ? el.disabled : null;
      }),
      (d: boolean | null) => d === true,
      5_000,
    );
    expect(disabled).toBe(true);
  });

  it('batch runs to completion with real pipeline', async () => {
    await clearLibrary(page);
    // 审计 F25：清空 DAG（跨 spec 残留节点会污染批处理图，evaluate_error）
    await clearPipelineGraph(page);
    await importFiles(page, ['gradient-1920x1080.jpg', 'gradient-1920x1080.png']);
    // 建 active pipeline（batch 从 active_pipeline 派生 preset）。
    // 审计 F25：后端执行要求图中含输入节点（image.input→算子 链）
    await addNode(page, 'exposure');
    await wireExecutablePipeline(page, 1);
    await jsClick(page, SEL.switchLibrary);
    await sendToBatch(page, 2);
    await expectVisible(page, SEL.batchView);
    const stat = await waitForBatchDone(page, 2);
    expect(stat).toContain('2');
    await expectText(page, SEL.batchStatCompleted, '2');
    await expectVisible(page, SEL.batchLog);
    await expectPoll(
      () => page.locator(SEL.logEntry).count(),
      (n) => n >= 1,
      5_000,
    );
  });

  it('batch-start enabled with queued items and starts a batch on click (functional side)', async () => {
    // 审计 F25：旧断言只覆盖 disabled 侧（空队列禁用）——补启用/功能侧：
    // 队列非空（上一测试批次已完成，isRunning 已复位）时按钮可点，
    // 点击触发真实动作（startBatchV2 → 第二批完成，batch-stat-completed 累加）。
    await jsClick(page, SEL.switchBatch);
    await expectVisible(page, SEL.batchView);
    // 队列非空 + 未运行 → 按钮启用
    await expectPoll(
      () => page.evaluate(() => {
        const b = (window as unknown as {
          __stores?: { useBatchStore?: { getState: () => { isRunning: boolean; queue: unknown[] } } };
        }).__stores?.useBatchStore?.getState();
        const el = document.querySelector('[data-testid="batch-start"]') as HTMLButtonElement | null;
        return { queue: b?.queue.length ?? 0, running: b?.isRunning ?? false, disabled: el ? el.disabled : null };
      }),
      (s) => s.queue > 0 && s.running === false && s.disabled === false,
      10_000,
    );
    // 点击 Start → 第二批真实运行并完成（后端 batch_status 按最新记录返回，
    // completed 计数非跨批累加——以 batch_id 变化 + 终态为完成证据）
    const beforeBatch = await page.evaluate(() => {
      const b = (window as unknown as {
        __stores?: { useBatchStore?: { getState: () => { status: { batch_id: string } | null } } };
      }).__stores?.useBatchStore?.getState();
      return b?.status?.batch_id ?? null;
    });
    await jsClick(page, SEL.batchStart);
    await expectPoll(
      () => page.evaluate((prev: string | null) => {
        const b = (window as unknown as {
          __stores?: { useBatchStore?: { getState: () => { status: { batch_id: string; state: string } | null } } };
        }).__stores?.useBatchStore?.getState();
        const st = b?.status;
        return st ? { changed: st.batch_id !== prev, state: st.state } : { changed: false, state: 'none' };
      }, beforeBatch),
      (s) => s.changed === true && s.state === 'completed',
      45_000,
    );
    // 第二批的输出文件落盘（OUTPUT_DIR 内，mtime 为新）
    const stat = await waitForBatchDone(page, 2);
    expect(stat).toContain('2');
  });

  it('batch log level filtering', async () => {
    // 前序测试已产生日志条目（batch 流程 invoke_ok 等）
    await jsClick(page, SEL.switchBatch);
    await page.wait(1500);
    const before = await page.locator(SEL.logEntry).count();
    expect(before).toBeGreaterThan(0);
    await selectValue(page, SEL.logLevelFilter, 'error');
    await page.wait(800);
    const afterError = await page.locator(SEL.logEntry).count();
    expect(afterError).toBeLessThan(before);
    // 恢复 All
    await selectValue(page, SEL.logLevelFilter, 'all');
  });
});
