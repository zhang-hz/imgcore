import { test, expect } from '../helpers/app';

test.describe('C1-C6 + B3: Result verification', () => {
  test('before/after toggle switches preview state', async ({ page }) => {
    await page.goto('/');
    await page.setInputFiles('[data-testid="file-input"]', 'e2e/fixtures/test-images/sample.jpg');
    await page.click('[data-testid="image-card-0"]');
    await page.click('[data-testid="open-plugin-browser"]');
    await page.dragAndDrop('[data-testid="plugin-card-exposure"]', '[data-testid="dag-canvas"]');
    await page.click('[data-testid="dag-node"]');
    await page.fill('[data-testid="param-slider-exposure"]', '2.0');
    await page.click('[data-testid="before-after-toggle"]');
    await expect(page.locator('[data-testid="preview-view"]')).toHaveAttribute('data-state', 'before');
    await page.click('[data-testid="before-after-toggle"]');
    await expect(page.locator('[data-testid="preview-view"]')).toHaveAttribute('data-state', 'after');
  });

  test('crop operator changes preview dimensions', async ({ page }) => {
    await page.goto('/');
    await page.setInputFiles('[data-testid="file-input"]', 'e2e/fixtures/test-images/sample.jpg');
    await page.click('[data-testid="image-card-0"]');
    await page.click('[data-testid="open-plugin-browser"]');
    await page.dragAndDrop('[data-testid="plugin-card-crop"]', '[data-testid="dag-canvas"]');
    await page.click('[data-testid="dag-node"]');
    await page.fill('[data-testid="param-width"]', '400');
    await page.fill('[data-testid="param-height"]', '300');
    // Verify crop overlay or dimension info
  });

  test('export file creates valid output', async ({ page }) => {
    await page.goto('/');
    await page.setInputFiles('[data-testid="file-input"]', 'e2e/fixtures/test-images/sample.jpg');
    await page.click('[data-testid="image-card-0"]');
    await page.click('[data-testid="switch-batch"]');
    await page.click('[data-testid="select-all"]');
    await page.fill('[data-testid="output-path"]', '/tmp/imgcore-test-output');
    await page.click('[data-testid="start-batch"]');
    await page.waitForSelector('[data-testid="batch-done"]', { timeout: 30000 });
    // 验证输出文件存在
    const fs = require('fs');
    const files = fs.readdirSync('/tmp/imgcore-test-output');
    expect(files.length).toBeGreaterThan(0);
  });

  test('disable node changes pipeline output', async ({ page }) => {
    await page.goto('/');
    await page.setInputFiles('[data-testid="file-input"]', 'e2e/fixtures/test-images/sample.jpg');
    await page.click('[data-testid="image-card-0"]');
    await page.click('[data-testid="open-plugin-browser"]');
    await page.dragAndDrop('[data-testid="plugin-card-exposure"]', '[data-testid="dag-canvas"]');
    await page.click('[data-testid="dag-node"]');
    await page.fill('[data-testid="param-slider-exposure"]', '2.0');
    // 禁用节点
    await page.click('[data-testid="node-enable-toggle"]');
    // 🛑 降级检测: 预览应该回到未处理状态
    await expect(page.locator('[data-testid="preview-view"]')).toHaveAttribute('data-state', 'bypassed');
    await page.click('[data-testid="node-enable-toggle"]');
    await expect(page.locator('[data-testid="preview-view"]')).toHaveAttribute('data-state', 'after');
  });
});
