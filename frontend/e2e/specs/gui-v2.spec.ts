import { test, expect } from '../helpers/app';
import { SEL } from '../selectors';

test.describe('GUI V2: Core Layout and Mode Switching', () => {
  test('mode switching renders correct layouts', async ({ page }) => {
    await page.goto('/');

    // Default mode should be visible
    await expect(page.locator(SEL.titlebar)).toBeVisible();

    // Switch to each mode and verify layout
    await page.click(SEL.switchLibrary);
    await expect(page.locator(SEL.statusMode)).toContainText('Library');

    await page.click(SEL.switchDevelop);
    await expect(page.locator(SEL.statusMode)).toContainText('Develop');

    await page.click(SEL.switchBatch);
    await expect(page.locator(SEL.statusMode)).toContainText('Batch');

    // Batch mode should show empty queue
    await expect(page.locator(SEL.batchQueueEmpty)).toBeVisible();
  });

  test('TitleBar shows mode switch and backend indicator', async ({ page }) => {
    await page.goto('/');

    await expect(page.locator(SEL.titlebar)).toBeVisible();
    await expect(page.locator(SEL.appTitle)).toContainText('PhotoPipeline');
    await expect(page.locator(SEL.modeSwitch)).toBeVisible();
    await expect(page.locator(SEL.switchLibrary)).toBeVisible();
    await expect(page.locator(SEL.switchDevelop)).toBeVisible();
    await expect(page.locator(SEL.switchBatch)).toBeVisible();
    await expect(page.locator(SEL.backendIndicator)).toBeVisible();
    await expect(page.locator(SEL.settingsButton)).toBeVisible();
  });

  test('Filmstrip shows image list', async ({ page }) => {
    await page.goto('/');

    // Switch to library mode to see filmstrip
    await page.click(SEL.switchLibrary);

    // Filmstrip should be visible with either images or empty state
    const filmstrip = page.locator(SEL.filmstripPanel);
    const filmstripEmpty = page.locator(SEL.filmstripEmpty);

    // One of these should exist
    await expect(filmstrip.or(filmstripEmpty).first()).toBeVisible();
  });

  test('Settings dialog opens and shows tabs', async ({ page }) => {
    await page.goto('/');

    // Open settings dialog
    await page.click(SEL.settingsButton);

    // Dialog should be visible
    await expect(page.locator(SEL.settingsDialog)).toBeVisible();

    // Tabs should be visible
    await expect(page.locator(SEL.settingsTabGeneral)).toBeVisible();
    await expect(page.locator(SEL.settingsTabBackend)).toBeVisible();
    await expect(page.locator(SEL.settingsTabOutput)).toBeVisible();
    await expect(page.locator(SEL.settingsTabAdvanced)).toBeVisible();
  });

  test('StatusBar shows backend status', async ({ page }) => {
    await page.goto('/');

    // Status bar should be visible
    await expect(page.locator(SEL.statusBar)).toBeVisible();

    // Backend status should be shown
    const backendStatus = page.locator(SEL.backendStatus);
    await expect(backendStatus).toBeVisible();

    // Mode tag should be visible
    const modeTag = page.locator(SEL.statusMode);
    await expect(modeTag).toBeVisible();

    // File count should be visible
    await expect(page.locator(SEL.fileCount)).toBeVisible();
  });
});
