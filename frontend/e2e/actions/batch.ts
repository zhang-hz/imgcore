// frontend/e2e/actions/batch.ts — Batch 批处理操作原语（内部自检）
// 真实链路（探针验证）：全选（Ctrl+A）→ 切回 Library（selectFile 会切 Develop，
// multi-select-bar 在 Library 内）→ 点击 send-to-batch → useAppStore 派发
// imgcore:send-to-batch → BatchQueue 监听 → startBatchV2（preset 空串 → 后端
// nil-UUID → 从 active_pipeline 派生，spec §9）→ batch_start 同步跑完 → 前端
// loadStatus（5s 轮询）+ batch_progress 事件更新 UI。
import type { E2EPage as Page } from '../webdriver/adapter';
import { expectPoll } from '../webdriver/expect';
import { SEL } from '../selectors';
import { selectAllFiles } from './files';
import { jsClick } from '../helpers/ui';
import { OUTPUT_DIR } from '../helpers/env';

/** 将全部选中图片发送到批处理（自动启动）；自检：batch-queue-row 数量匹配 */
export async function sendToBatch(page: Page, count: number): Promise<void> {
  await selectAllFiles(page);
  // 审计 F25：批处理输出目录显式指向 .e2e-run/output（OUTPUT_DIR）——
  // 后端 F23 拒绝把输出写入含源文件的目录（默认 output_dir="." = 应用 cwd
  // = frontend/，其下含 fixtures 副本），显式干净目录避免 batch_output_conflict。
  // concurrency=1：并行解码的 decode_done 无 file_id，同毫秒条目被
  // useLogStore 指纹去重合并（计数指纹不可靠）——串行解码保证逐文件指纹可观测。
  await page.evaluate((outDir: string) => {
    const w = window as unknown as {
      __stores?: { useBatchStore?: { getState: () => { updateParams: (p: Record<string, unknown>) => void } } };
    };
    w.__stores?.useBatchStore?.getState().updateParams({ outputDir: outDir, concurrency: 1 });
  }, OUTPUT_DIR);
  // selectFile 自动切 Develop → 回 Library 让 multi-select-bar 可见
  await jsClick(page, SEL.switchLibrary);
  await page.locator(SEL.sendToBatch).waitForVisible(5_000);
  await jsClick(page, SEL.sendToBatch);
  await page.locator(SEL.batchQueueRow).waitForCount(count, 15_000);
}

/** 等待批处理完成（batch-stat-completed 计数达标）；自检：返回最终统计文本 */
export async function waitForBatchDone(page: Page, count: number): Promise<string> {
  const stat = await expectPoll(
    () => page.evaluate(() => {
      const el = document.querySelector('[data-testid="batch-stat-completed"]');
      return el ? (el.textContent ?? '').trim() : '';
    }),
    (t) => t.length > 0 && parseInt(t, 10) >= count,
    45_000,
  );
  await page.wait(1000);
  return stat;
}

/** 取消批处理（batch-stop 按钮）；自检：按钮存在即点击 */
export async function cancelBatch(page: Page): Promise<void> {
  await jsClick(page, SEL.batchStop);
}
