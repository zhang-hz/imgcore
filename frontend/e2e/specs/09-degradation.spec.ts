import { test, expect } from '../helpers/app';

test.describe('🛑 Z1: Degradation detection suite', () => {
  test('slider change must update preview', async ({ page, watchdog }) => {
    await page.goto('/');
    await page.setInputFiles('[data-testid="file-input"]', 'e2e/fixtures/test-images/sample.jpg');
    await page.click('[data-testid="image-card-0"]');
    await page.click('[data-testid="open-plugin-browser"]');
    await page.dragAndDrop('[data-testid="plugin-card-exposure"]', '[data-testid="dag-canvas"]');
    await page.click('[data-testid="dag-node"]');
    // 🛑 降级检测: 预览必须更新
    const updated = await watchdog.expectSliderUpdatesPreview(
      '[data-testid="param-slider-exposure"]',
      '[data-testid="preview-img"]',
      '1.5'
    );
    expect(updated).toBe(true);
  });

  test('no silent console errors during normal operation', async ({ page, watchdog }) => {
    await page.goto('/');
    await page.setInputFiles('[data-testid="file-input"]', 'e2e/fixtures/test-images/sample.jpg');
    await page.click('[data-testid="image-card-0"]');
    await page.click('[data-testid="open-plugin-browser"]');
    await page.dragAndDrop('[data-testid="plugin-card-exposure"]', '[data-testid="dag-canvas"]');
    await page.click('[data-testid="dag-node"]');
    await page.fill('[data-testid="param-slider-exposure"]', '2.0');
    // 🛑 Watchdog 自动检测 console.error
    // 显式调用降级检测
    await watchdog.expectNoConsoleErrors();
  });

  test('schema load failure shows error not empty panel', async ({ page, watchdog }) => {
    await page.goto('/');
    await page.click('[data-testid="open-plugin-browser"]');
    await page.dragAndDrop('[data-testid="plugin-card-exposure"]', '[data-testid="dag-canvas"]');
    // 模拟 schema 加载失败
    await page.evaluate(() => { window.__SIMULATE_SCHEMA_ERROR = true; });
    await page.click('[data-testid="dag-node"]');
    // 🛑 降级检测: 必须显示错误，不能是空白面板
    await expect(page.locator('[data-testid="schema-error"]')).toBeVisible();
    await expect(page.locator('[data-testid="retry-button"]')).toBeVisible();
  });

  test('override must not affect other images', async ({ page, watchdog }) => {
    await page.goto('/');
    await page.setInputFiles('[data-testid="file-input"]', [
      'e2e/fixtures/test-images/sample.jpg',
      'e2e/fixtures/test-images/sample2.jpg',
    ]);
    await page.click('[data-testid="image-card-0"]');
    await page.click('[data-testid="open-plugin-browser"]');
    await page.dragAndDrop('[data-testid="plugin-card-exposure"]', '[data-testid="dag-canvas"]');
    await page.click('[data-testid="dag-node"]');
    await page.click('[data-testid="context-bar-image"]');
    await page.fill('[data-testid="param-slider-exposure"]', '2.0');
    // 切换到第二张图
    await page.click('[data-testid="image-card-1"]');
    await page.click('[data-testid="dag-node"]');
    // 🛑 降级检测: Override 不能泄漏到其他图片
    await expect(page.locator('[data-testid="override-dot-exposure"]')).toHaveAttribute('data-state', 'inherited');
  });

  test('pipeline with disconnected node warns but not blocks', async ({ page, watchdog }) => {
    await page.goto('/');
    await page.click('[data-testid="open-plugin-browser"]');
    await page.dragAndDrop('[data-testid="plugin-card-exposure"]', '[data-testid="dag-canvas"]');
    await page.dragAndDrop('[data-testid="plugin-card-tone-curve"]', '[data-testid="dag-canvas"]');
    // 不连接第二个节点
    // 🛑 降级检测: 必须有断开连接警告
    await expect(page.locator('[data-testid="disconnected-warning"]')).toBeVisible();
  });

  test('parameter must return to default on reset', async ({ page, watchdog }) => {
    await page.goto('/');
    await page.click('[data-testid="open-plugin-browser"]');
    await page.dragAndDrop('[data-testid="plugin-card-exposure"]', '[data-testid="dag-canvas"]');
    await page.click('[data-testid="dag-node"]');
    await page.fill('[data-testid="param-slider-exposure"]', '3.0');
    await page.click('[data-testid="reset-params"]');
    // 🛑 降级检测: 必须恢复默认值
    const val = await page.inputValue('[data-testid="param-slider-exposure"]');
    expect(val).toBe('0'); // 默认值
  });

  test('no UI freeze during batch processing', async ({ page, watchdog }) => {
    await page.goto('/');
    await page.click('[data-testid="open-plugin-browser"]');
    await page.dragAndDrop('[data-testid="plugin-card-exposure"]', '[data-testid="dag-canvas"]');
    await page.setInputFiles('[data-testid="file-input"]', [
      'e2e/fixtures/test-images/sample.jpg',
      'e2e/fixtures/test-images/sample2.jpg',
    ]);
    await page.click('[data-testid="switch-batch"]');
    await page.click('[data-testid="select-all"]');
    await page.fill('[data-testid="output-path"]', '/tmp/imgcore-test-output');
    await page.click('[data-testid="start-batch"]');
    // 批处理过程中 UI 应该保持响应
    await page.waitForTimeout(2000);
    await expect(page.locator('[data-testid="batch-queue"]')).toBeVisible();
    // Wait for completion
    await page.waitForSelector('[data-testid="batch-done"]', { timeout: 30000 });
  });
});
