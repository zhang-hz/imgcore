// frontend/e2e/actions/batch.ts — Batch 批处理操作原语（内部自检）
// 注：batch-pause / batch-resume / batch-stop / batch-retry 在现有 spec 与前端
// DOM 中未出现 [UNVERIFIED]，T7b 迁移时按真实 DOM 核对调整。
import { Page, expect } from '@playwright/test';
import { SEL } from '../selectors';

/** 将当前选中图片发送到批处理队列；自检：queue-item 数量匹配 */
export async function sendToBatch(page: Page, count: number): Promise<void> {
  await page.locator(SEL.sendToBatch).click();
  await expect(page.locator(SEL.batchQueue).locator(SEL.queueItem))
    .toHaveCount(count, { timeout: 10_000 });
}

/** 启动批处理；自检：batch-status 不再 Blocked，且进入运行/完成指示 */
export async function startBatch(page: Page): Promise<void> {
  await page.locator(SEL.startBatch).click();
  await expect(page.locator(SEL.batchStatus)).not.toHaveText(/Blocked/, { timeout: 10_000 });
  await page
    .locator(SEL.progressBar)
    .or(page.locator(SEL.batchDone))
    .first()
    .waitFor({ state: 'visible', timeout: 15_000 });
}

/** [UNVERIFIED] 暂停批处理 */
export async function pauseBatch(page: Page): Promise<void> {
  await page.locator(SEL.batchPause).click();
  await expect(page.locator(SEL.batchPause)).toBeVisible({ timeout: 5_000 });
}

/** [UNVERIFIED] 恢复批处理 */
export async function resumeBatch(page: Page): Promise<void> {
  await page.locator(SEL.batchResume).click();
  await expect(page.locator(SEL.batchStatus)).not.toHaveText(/Blocked/, { timeout: 10_000 });
}

/** [UNVERIFIED] 取消批处理；自检：batch-status 不再运行中 */
export async function cancelBatch(page: Page): Promise<void> {
  await page.locator(SEL.batchStop).click();
  await expect(page.locator(SEL.batchStatus)).not.toHaveText(/running/i, { timeout: 10_000 });
}

/** [UNVERIFIED] 重试失败项；自检：batch-status 不再 Blocked */
export async function retryBatch(page: Page): Promise<void> {
  await page.locator(SEL.batchRetry).click();
  await expect(page.locator(SEL.batchStatus)).not.toHaveText(/Blocked/, { timeout: 10_000 });
}
