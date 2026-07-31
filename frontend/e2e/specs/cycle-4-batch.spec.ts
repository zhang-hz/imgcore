import { test, expect } from '../helpers/app';
import { SEL } from '../selectors';

test.describe('Cycle 4: Batch View', () => {
  test('T1: Batch layout displays all panels', async ({ page }) => {
    await page.goto('/');
    await page.click(SEL.switchBatch);
    await expect(page.locator(SEL.batchView)).toBeVisible();
    await expect(page.locator(SEL.batchQueue)).toBeVisible();
    await expect(page.locator(SEL.batchProgress)).toBeVisible();
    await expect(page.locator(SEL.batchParams)).toBeVisible();
    await expect(page.locator(SEL.batchLog)).toBeVisible();
  });

  test('T2: Apply to All button visible', async ({ page }) => {
    await page.goto('/');
    await page.click(SEL.switchBatch);
    await expect(page.locator(SEL.applyToAll)).toBeVisible();
  });

  test('T3: Log filter control visible', async ({ page }) => {
    await page.goto('/');
    await page.click(SEL.switchBatch);
    await expect(page.locator(SEL.batchLog)).toBeVisible();
    await expect(page.locator(SEL.logLevelFilter)).toBeVisible();
  });
});
