import { test, expect } from '../helpers/app';
import { expectCount, expectValue } from '../helpers/assertions';

test.describe('A6+B1: Parameter panel and schema validation', () => {
  test('adjust slider and verify value', async ({ page, watchdog }) => {
    await page.goto('/');
    await page.click('[data-testid="open-plugin-browser"]');
    await page.dragAndDrop('[data-testid="plugin-card-exposure"]', '[data-testid="dag-canvas"]');
    await page.click('[data-testid="dag-node"]');
    const slider = page.locator('[data-testid="param-slider-exposure"]');
    await slider.fill('1.5');
    await expect(slider).toHaveValue('1.5');
    // 🛑 降级检测
    await watchdog.expectSliderUpdatesPreview(
      '[data-testid="param-slider-exposure"]',
      '[data-testid="preview-img"]',
      '1.5'
    );
  });

  test('slider out of range is clamped with indicator', async ({ page }) => {
    await page.goto('/');
    await page.click('[data-testid="open-plugin-browser"]');
    await page.dragAndDrop('[data-testid="plugin-card-exposure"]', '[data-testid="dag-canvas"]');
    await page.click('[data-testid="dag-node"]');
    await page.fill('[data-testid="param-slider-exposure"]', '999');
    // 🛑 降级检测: 必须有裁剪指示
    await expect(page.locator('[data-testid="param-clamped-indicator"]')).toBeVisible();
    const val = await page.inputValue('[data-testid="param-slider-exposure"]');
    expect(Number(val)).toBeLessThanOrEqual(5.0);
  });

  test('enum dropdown selection', async ({ page }) => {
    await page.goto('/');
    await page.click('[data-testid="open-plugin-browser"]');
    await page.dragAndDrop('[data-testid="plugin-card-white-balance"]', '[data-testid="dag-canvas"]');
    await page.click('[data-testid="dag-node"]');
    await page.selectOption('[data-testid="param-enum-white-balance"]', 'daylight');
    await expect(page.locator('[data-testid="param-enum-white-balance"]')).toHaveValue('daylight');
  });

  test('boolean toggle', async ({ page }) => {
    await page.goto('/');
    await page.click('[data-testid="open-plugin-browser"]');
    await page.dragAndDrop('[data-testid="plugin-card-contrast"]', '[data-testid="dag-canvas"]');
    await page.click('[data-testid="dag-node"]');
    await page.click('[data-testid="param-bool-enabled"]');
    await expect(page.locator('[data-testid="param-bool-enabled"]')).toBeChecked();
  });

  test('no node selected shows empty state', async ({ page }) => {
    await page.goto('/');
    await expect(page.locator('[data-testid="parameter-panel-empty"]')).toBeVisible();
  });
});
