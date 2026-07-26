import { test, expect } from '../helpers/app';

test.describe('GUI V2: Core Layout and Mode Switching', () => {
  test('mode switching renders correct layouts', async ({ page }) => {
    await page.goto('/');

    // Default mode should be visible
    await expect(page.locator('[data-testid="titlebar"]')).toBeVisible();

    // Switch to each mode and verify layout
    await page.click('[data-testid="switch-library"]');
    await expect(page.locator('[data-testid="status-mode"]')).toContainText('Library');

    await page.click('[data-testid="switch-develop"]');
    await expect(page.locator('[data-testid="status-mode"]')).toContainText('Develop');

    await page.click('[data-testid="switch-batch"]');
    await expect(page.locator('[data-testid="status-mode"]')).toContainText('Batch');

    // Batch mode should show empty queue
    await expect(page.locator('[data-testid="batch-queue-empty"]')).toBeVisible();
  });

  test('TitleBar shows mode switch and backend indicator', async ({ page }) => {
    await page.goto('/');

    await expect(page.locator('[data-testid="titlebar"]')).toBeVisible();
    await expect(page.locator('[data-testid="app-title"]')).toContainText('PhotoPipeline');
    await expect(page.locator('[data-testid="mode-switch"]')).toBeVisible();
    await expect(page.locator('[data-testid="switch-library"]')).toBeVisible();
    await expect(page.locator('[data-testid="switch-develop"]')).toBeVisible();
    await expect(page.locator('[data-testid="switch-batch"]')).toBeVisible();
    await expect(page.locator('[data-testid="backend-indicator"]')).toBeVisible();
    await expect(page.locator('[data-testid="settings-button"]')).toBeVisible();
  });

  test('Filmstrip shows image list', async ({ page }) => {
    await page.goto('/');

    // Switch to library mode to see filmstrip
    await page.click('[data-testid="switch-library"]');

    // Filmstrip should be visible with either images or empty state
    const filmstrip = page.locator('[data-testid="filmstrip-panel"]');
    const filmstripEmpty = page.locator('[data-testid="filmstrip-empty"]');

    // One of these should exist
    await expect(filmstrip.or(filmstripEmpty).first()).toBeVisible();
  });

  test('Settings dialog opens and shows tabs', async ({ page }) => {
    await page.goto('/');

    // Open settings dialog
    await page.click('[data-testid="settings-button"]');

    // Dialog should be visible
    await expect(page.locator('[data-testid="settings-dialog"]')).toBeVisible();

    // Tabs should be visible
    await expect(page.locator('[data-testid="settings-tab-general"]')).toBeVisible();
    await expect(page.locator('[data-testid="settings-tab-backend"]')).toBeVisible();
    await expect(page.locator('[data-testid="settings-tab-output"]')).toBeVisible();
    await expect(page.locator('[data-testid="settings-tab-advanced"]')).toBeVisible();
  });

  test('StatusBar shows backend status', async ({ page }) => {
    await page.goto('/');

    // Status bar should be visible
    await expect(page.locator('[data-testid="status-bar"]')).toBeVisible();

    // Backend status should be shown
    const backendStatus = page.locator('[data-testid="backend-status"]');
    await expect(backendStatus).toBeVisible();

    // Mode tag should be visible
    const modeTag = page.locator('[data-testid="status-mode"]');
    await expect(modeTag).toBeVisible();

    // File count should be visible
    await expect(page.locator('[data-testid="file-count"]')).toBeVisible();
  });
});
