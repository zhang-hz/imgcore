import { test, expect } from '../helpers/app';

test.describe('Cycle 4: Batch View', () => {
  test('T1: Batch layout displays all panels', async ({ page }) => {
    await page.goto('/');
    await page.click('[data-testid="switch-batch"]');
    await expect(page.locator('[data-testid="batch-view"]')).toBeVisible();
    await expect(page.locator('[data-testid="batch-queue"]')).toBeVisible();
    await expect(page.locator('[data-testid="batch-progress"]')).toBeVisible();
    await expect(page.locator('[data-testid="batch-params"]')).toBeVisible();
    await expect(page.locator('[data-testid="batch-log"]')).toBeVisible();
  });

  test('T2: Apply to All button visible', async ({ page }) => {
    await page.goto('/');
    await page.click('[data-testid="switch-batch"]');
    await expect(page.locator('[data-testid="apply-to-all"]')).toBeVisible();
  });

  test('T3: Log filter control visible', async ({ page }) => {
    await page.goto('/');
    await page.click('[data-testid="switch-batch"]');
    await expect(page.locator('[data-testid="batch-log"]')).toBeVisible();
    await expect(page.locator('[data-testid="log-level-filter"]')).toBeVisible();
  });
});
