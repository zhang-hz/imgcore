import { test, expect } from '../helpers/app';
import { SEL } from '../selectors';

test.describe('Cycle 3: Library Complete', () => {
  test('T1: Library layout with sort and filter controls', async ({ page }) => {
    await page.goto('/');
    await page.click(SEL.switchLibrary);
    await expect(page.locator(SEL.libraryView)).toBeVisible();
    await expect(page.locator(SEL.sortBar)).toBeVisible();
    await expect(page.locator(SEL.filterSearch)).toBeVisible();
    await expect(page.locator(SEL.filmstripPanel)).toBeVisible();
  });

  test('T2: Group chips visible', async ({ page }) => {
    await page.goto('/');
    await page.click(SEL.switchLibrary);
    await expect(page.locator(SEL.groupChips)).toBeVisible();
  });

  test('T3: Multi-select across Library', async ({ page }) => {
    await page.goto('/');
    const cards = page.locator(SEL.imageCard);
    if (await cards.count() >= 2) {
      await cards.nth(0).click();
      await cards.nth(1).click({ modifiers: ['Control'] });
      await expect(page.locator(SEL.multiSelectBar)).toBeVisible();
    }
  });

  test('T4: Info panel visible', async ({ page }) => {
    await page.goto('/');
    await page.click(SEL.switchLibrary);
    await expect(page.locator(SEL.infoPanel)).toBeVisible();
  });
});
