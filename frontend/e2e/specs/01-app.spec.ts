import { test, expect } from '../helpers/app';
import { SEL } from '../selectors';

test.describe('A1: App lifecycle and mode switching', () => {
  test('app launches and shows empty state', async ({ page }) => {
    await page.goto('/');
    await expect(page.locator(SEL.titlebar)).toBeVisible();
    await expect(page.locator(SEL.statusBar)).toBeVisible();
    await expect(page.locator(SEL.statusMode)).toContainText('Develop');
    await expect(page.locator(SEL.filmstripEmpty)).toBeVisible();
    await expect(page.locator(SEL.previewEmpty)).toBeVisible();
  });

  test('mode switching between Develop and Batch', async ({ page }) => {
    await page.goto('/');
    await page.click(SEL.switchBatch);
    await expect(page.locator(SEL.batchLayout)).toBeVisible();
    await expect(page.locator(SEL.statusMode)).toContainText('Batch');
    await page.click(SEL.switchDevelop);
    await expect(page.locator(SEL.developView)).toBeVisible();
    await expect(page.locator(SEL.statusMode)).toContainText('Develop');
  });

  test('title bar shows app name and settings button', async ({ page }) => {
    await page.goto('/');
    await expect(page.locator(SEL.appTitle)).toContainText('PhotoPipeline');
    await expect(page.locator(SEL.settingsButton)).toBeVisible();
  });

  test('status bar displays file count', async ({ page }) => {
    await page.goto('/');
    await expect(page.locator(SEL.fileCount)).toContainText('0 files');
  });
});
