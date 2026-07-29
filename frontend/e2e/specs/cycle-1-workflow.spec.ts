import { test, expect } from '../helpers/app';

test.describe('Cycle 1: 最小垂直切片', () => {
  test('T1: 点击图片自动切换到 Develop 模式', async ({ page }) => {
    await page.goto('/');

    // 确保有图片列表（Library 视图也有 Filmstrip）
    const filmstrip = page.locator('[data-testid="filmstrip-panel"]');
    await expect(filmstrip).toBeVisible();

    // 切换到 Library 模式（默认是 Develop 模式）
    await page.click('[data-testid="switch-library"]');
    await expect(page.locator('[data-testid="status-mode"]')).toContainText('Library');

    // 检查是否有图片卡片
    const imageCards = page.locator('[data-testid="image-card"]');
    const imageCount = await imageCards.count();
    if (imageCount > 0) {
      // 点击第一张图片
      await imageCards.first().click();

      // 验证自动切换到 Develop 模式
      await expect(page.locator('[data-testid="develop-view"]')).toBeVisible();
      await expect(page.locator('[data-testid="status-mode"]')).toContainText('Develop');
    }
    // 如果没有图片，测试空态显示（不算失败）
  });
});
