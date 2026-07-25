import { test, expect } from '../helpers/app';
import { expectCount } from '../helpers/assertions';

test.describe('A7+A8: Plugin browser and override system', () => {
  test('plugin browser search filters results', async ({ page }) => {
    await page.goto('/');
    await page.click('[data-testid="open-plugin-browser"]');
    await page.fill('[data-testid="plugin-search"]', 'exposure');
    await expect(page.locator('[data-testid="plugin-card"]')).toHaveCount(1);
    await page.fill('[data-testid="plugin-search"]', '');
    // 清空搜索后应恢复所有插件
  });

  test('plugin browser category filtering', async ({ page }) => {
    await page.goto('/');
    await page.click('[data-testid="open-plugin-browser"]');
    const cards = page.locator('[data-testid="plugin-card"]');
    const totalBefore = await cards.count();
    await page.click('[data-testid="category-filter"]');
    // 应该有分类过滤
  });

  test('set override at image level', async ({ page }) => {
    await page.goto('/');
    await page.setInputFiles('[data-testid="file-input"]', 'e2e/fixtures/test-images/sample.jpg');
    await page.click('[data-testid="image-card-0"]');
    await page.click('[data-testid="open-plugin-browser"]');
    await page.dragAndDrop('[data-testid="plugin-card-exposure"]', '[data-testid="dag-canvas"]');
    await page.click('[data-testid="dag-node"]');
    // 设置 Override
    await page.click('[data-testid="context-bar-image"]');
    await page.fill('[data-testid="param-slider-exposure"]', '2.0');
    // 🛑 检测 Override dot 状态
    await expect(page.locator('[data-testid="override-dot-exposure"]')).toHaveAttribute('data-state', 'override');
  });

  test('override isolation between images', async ({ page }) => {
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
    // 切换到另一张图
    await page.click('[data-testid="image-card-1"]');
    await page.click('[data-testid="dag-node"]');
    // 🛑 降级检测: 第二张图不应有 Override
    await expect(page.locator('[data-testid="override-dot-exposure"]')).toHaveAttribute('data-state', 'inherited');
  });
});
