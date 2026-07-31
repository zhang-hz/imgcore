import { test, expect } from '../helpers/app';
import { importFiles, addNode } from '../actions';
import { SEL } from '../selectors';

test.describe('A9+B4: Batch processing', () => {
  test('batch mode shows empty queue', async ({ page }) => {
    await page.goto('/');
    await page.click(SEL.switchBatch);
    await expect(page.locator(SEL.batchQueueEmpty)).toBeVisible();
  });

  test('start batch without pipeline shows error', async ({ page }) => {
    await page.goto('/');
    await importFiles(page, ['gradient-1920x1080.jpg']);
    await page.click(SEL.switchBatch);
    await page.click(SEL.startBatch);
    await expect(page.locator(SEL.batchError)).toBeVisible();
    await expect(page.locator(SEL.batchStatus)).toContainText('Blocked');
  });

  test('batch progress updates correctly', async ({ page }) => {
    await page.goto('/');
    await page.click(SEL.openPluginBrowser);
    await addNode(page, 'exposure');
    await importFiles(page, ['gradient-1920x1080.jpg', 'gradient-1920x1080.png']);
    await page.click(SEL.switchBatch);
    await page.click(SEL.selectAll);
    await page.fill(SEL.outputPath, '/tmp/imgcore-test-output');
    await page.click(SEL.startBatch);
    await expect(page.locator(SEL.progressBar)).toBeVisible();
    // 等待完成
    await page.waitForSelector(SEL.batchDone, { timeout: 30000 });
    await expect(page.locator(SEL.batchSummary)).toContainText('completed');
    await expect(page.locator(SEL.batchLog)).toBeVisible();
  });

  test('batch log level filtering', async ({ page }) => {
    await page.goto('/');
    // 空壳补齐（brief Step 4）：制造日志（导入 + 批处理运行产生 info/warn 条目）
    await page.click(SEL.openPluginBrowser);
    await addNode(page, 'exposure');
    await importFiles(page, ['gradient-1920x1080.jpg', 'gradient-1920x1080.png']);
    await page.click(SEL.switchBatch);
    await page.click(SEL.selectAll);
    await page.fill(SEL.outputPath, '/tmp/imgcore-test-output');
    await page.click(SEL.startBatch);
    await page.waitForSelector(SEL.batchDone, { timeout: 30000 });
    const logEntries = page.locator(SEL.logEntry);
    await expect(logEntries.first()).toBeVisible({ timeout: 10_000 });
    const before = await logEntries.count();
    // 切换筛选到 error 级别
    await page.selectOption(SEL.logFilter, 'error');
    // 补断言：error 级筛选下条目数量减少（无 error 时归零）
    await expect
      .poll(async () => page.locator(SEL.logEntry).count(), { timeout: 5_000 })
      .toBeLessThan(before);
  });

  test('batch with invalid output path shows error', async ({ page }) => {
    await page.goto('/');
    await page.click(SEL.openPluginBrowser);
    await addNode(page, 'exposure');
    await importFiles(page, ['gradient-1920x1080.jpg']);
    await page.click(SEL.switchBatch);
    await page.click(SEL.selectAll);
    await page.fill(SEL.outputPath, '/nonexistent/path/');
    await page.click(SEL.startBatch);
    await expect(page.locator(SEL.batchError)).toBeVisible();
  });
});
