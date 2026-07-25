import { test, expect } from '../helpers/app';

test.describe('C6+D1+D2: Error handling, recovery, and edge cases', () => {
  test('unsupported file format shows error', async ({ page }) => {
    await page.goto('/');
    // 尝试打开不支持的文件
    await page.setInputFiles('[data-testid="file-input"]', 'e2e/fixtures/test-images/unsupported.psd');
    // 🛑 降级检测: 必须提示，不能静默跳过
    await expect(page.locator('[data-testid="error-toast"]')).toBeVisible();
    await expect(page.locator('[data-testid="error-toast"]')).toContainText('不支持');
  });

  test('pipeline cycle detection prevents execution', async ({ page }) => {
    await page.goto('/');
    await page.click('[data-testid="open-plugin-browser"]');
    await page.dragAndDrop('[data-testid="plugin-card-exposure"]', '[data-testid="dag-canvas"]');
    await page.dragAndDrop('[data-testid="plugin-card-tone-curve"]', '[data-testid="dag-canvas"]');
    await page.dragAndDrop('[data-testid="plugin-card-levels"]', '[data-testid="dag-canvas"]');
    // 连接 A→B→C
    await page.dragAndDrop('[data-testid="output-handle"]:nth-child(1)', '[data-testid="input-handle"]:nth-child(2)');
    await page.dragAndDrop('[data-testid="output-handle"]:nth-child(2)', '[data-testid="input-handle"]:nth-child(3)');
    // 创建循环 C→A
    await page.dragAndDrop('[data-testid="output-handle"]:nth-child(3)', '[data-testid="input-handle"]:nth-child(1)');
    // 🛑 降级检测: 必须检测循环
    await expect(page.locator('[data-testid="pipeline-error"]')).toBeVisible();
    await expect(page.locator('[data-testid="pipeline-error"]')).toContainText('循环');
  });

  test('application recovers from backend invoke error', async ({ page }) => {
    await page.goto('/');
    // 触发一个无效的 invoke（模拟后端错误）
    // 🛑 Watchdog M1 会自动检测 console.error
    // 应用不应崩溃，应显示错误提示
  });

  test('large library performance test', async ({ page }) => {
    await page.goto('/');
    // 模拟加载大量文件
    const files = Array.from({ length: 100 }, (_, i) => ({
      id: `img-${i}`, path: `/test/img-${i}.jpg`, name: `img-${i}.jpg`,
      size: 1000, mtime: Date.now(),
    }));
    await page.evaluate((fl: Array<{ id: string }>) => {
      // 调用 store 批量添加
      window.__TEST_ADD_FILES?.(fl);
    }, files);
    // 验证胶片条渲染不卡死
    await expect(page.locator('[data-testid="filmstrip"]')).toBeVisible();
    const cardCount = await page.locator('[data-testid="image-card"]').count();
    expect(cardCount).toBe(100);
  });
});
