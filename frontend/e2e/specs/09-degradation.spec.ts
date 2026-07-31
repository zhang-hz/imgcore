import { test, expect } from '../helpers/app';
import { importFiles, addNode, selectNode, imageCardByIdx } from '../actions';
import { SEL } from '../selectors';

test.describe('🛑 Z1: Degradation detection suite', () => {
  test('slider change must update preview', async ({ page, watchdog }) => {
    await page.goto('/');
    await importFiles(page, ['gradient-1920x1080.jpg']);
    await page.click(imageCardByIdx(0));
    await page.click(SEL.openPluginBrowser);
    await addNode(page, 'exposure');
    await selectNode(page, 0);
    // 🛑 降级检测: 预览必须更新
    const updated = await watchdog.expectSliderUpdatesPreview(
      SEL.paramSliderExposure,
      SEL.previewImg,
      '1.5'
    );
    expect(updated).toBe(true);
  });

  test('no silent console errors during normal operation', async ({ page, watchdog }) => {
    await page.goto('/');
    await importFiles(page, ['gradient-1920x1080.jpg']);
    await page.click(imageCardByIdx(0));
    await page.click(SEL.openPluginBrowser);
    await addNode(page, 'exposure');
    await selectNode(page, 0);
    await page.fill(SEL.paramSliderExposure, '2.0');
    // 🛑 Watchdog 自动检测 console.error
    // 显式调用降级检测
    await watchdog.expectNoConsoleErrors();
  });

  test('schema load failure shows error not empty panel', async ({ page, watchdog }) => {
    await page.goto('/');
    await page.click(SEL.openPluginBrowser);
    await addNode(page, 'exposure');
    // 模拟 schema 加载失败
    await page.evaluate(() => { (window as { __SIMULATE_SCHEMA_ERROR?: boolean }).__SIMULATE_SCHEMA_ERROR = true; });
    await page.click(SEL.dagNode);
    // 🛑 降级检测: 必须显示错误，不能是空白面板
    await expect(page.locator(SEL.schemaError)).toBeVisible();
    await expect(page.locator(SEL.retryButton)).toBeVisible();
  });

  test('override must not affect other images', async ({ page, watchdog }) => {
    await page.goto('/');
    await importFiles(page, ['gradient-1920x1080.jpg', 'gradient-1920x1080.png']);
    await page.click(imageCardByIdx(0));
    await page.click(SEL.openPluginBrowser);
    await addNode(page, 'exposure');
    await selectNode(page, 0);
    await page.click(SEL.contextBarImage);
    await page.fill(SEL.paramSliderExposure, '2.0');
    // 切换到第二张图
    await page.click(imageCardByIdx(1));
    await page.click(SEL.dagNode);
    // 🛑 降级检测: Override 不能泄漏到其他图片
    await expect(page.locator(SEL.overrideDotExposure)).toHaveAttribute('data-state', 'inherited');
  });

  test('pipeline with disconnected node warns but not blocks', async ({ page, watchdog }) => {
    await page.goto('/');
    await page.click(SEL.openPluginBrowser);
    await addNode(page, 'exposure');
    await addNode(page, 'tone-curve');
    // 不连接第二个节点
    // 🛑 降级检测: 必须有断开连接警告
    await expect(page.locator(SEL.disconnectedWarning)).toBeVisible();
  });

  test('parameter must return to default on reset', async ({ page, watchdog }) => {
    await page.goto('/');
    await page.click(SEL.openPluginBrowser);
    await addNode(page, 'exposure');
    await selectNode(page, 0);
    await page.fill(SEL.paramSliderExposure, '3.0');
    await page.click(SEL.resetParams);
    // 🛑 降级检测: 必须恢复默认值
    const val = await page.inputValue(SEL.paramSliderExposure);
    expect(val).toBe('0'); // 默认值
  });

  test('no UI freeze during batch processing', async ({ page, watchdog }) => {
    await page.goto('/');
    await page.click(SEL.openPluginBrowser);
    await addNode(page, 'exposure');
    await importFiles(page, ['gradient-1920x1080.jpg', 'gradient-1920x1080.png']);
    await page.click(SEL.switchBatch);
    await page.click(SEL.selectAll);
    await page.fill(SEL.outputPath, '/tmp/imgcore-test-output');
    await page.click(SEL.startBatch);
    // 批处理过程中 UI 应该保持响应
    await page.waitForTimeout(2000);
    await expect(page.locator(SEL.batchQueue)).toBeVisible();
    // Wait for completion
    await page.waitForSelector(SEL.batchDone, { timeout: 30000 });
  });
});
