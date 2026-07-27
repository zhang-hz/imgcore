import { test, expect } from '../helpers/app';

test.describe('A1: App lifecycle and mode switching', () => {
  test('app launches and shows empty state', async ({ page }) => {
    await page.goto('/');
    await expect(page.locator('[data-testid="titlebar"]')).toBeVisible();
    await expect(page.locator('[data-testid="status-bar"]')).toBeVisible();
    await expect(page.locator('[data-testid="status-mode"]')).toContainText('Develop');
    await expect(page.locator('[data-testid="filmstrip-empty"]')).toBeVisible();
    await expect(page.locator('[data-testid="preview-empty"]')).toBeVisible();
  });

  test('mode switching between Develop and Batch', async ({ page }) => {
    await page.goto('/');
    await page.click('[data-testid="switch-batch"]');
    await expect(page.locator('[data-testid="batch-layout"]')).toBeVisible();
    await expect(page.locator('[data-testid="status-mode"]')).toContainText('Batch');
    await page.click('[data-testid="switch-develop"]');
    await expect(page.locator('[data-testid="develop-view"]')).toBeVisible();
    await expect(page.locator('[data-testid="status-mode"]')).toContainText('Develop');
  });

  test('title bar shows app name and settings button', async ({ page }) => {
    await page.goto('/');
    await expect(page.locator('[data-testid="app-title"]')).toContainText('PhotoPipeline');
    await expect(page.locator('[data-testid="settings-button"]')).toBeVisible();
  });

  test('status bar displays file count', async ({ page }) => {
    await page.goto('/');
    await expect(page.locator('[data-testid="file-count"]')).toContainText('0 files');
  });
});
