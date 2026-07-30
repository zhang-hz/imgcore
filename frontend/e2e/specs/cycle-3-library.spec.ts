import { test, expect } from '../helpers/app';

test.describe('Cycle 3: Library Complete', () => {
  test('T1: Library layout with sort and filter controls', async ({ page }) => {
    await page.goto('/');
    await page.click('[data-testid="switch-library"]');
    await expect(page.locator('[data-testid="library-view"]')).toBeVisible();
    await expect(page.locator('[data-testid="sort-bar"]')).toBeVisible();
    await expect(page.locator('[data-testid="filter-search"]')).toBeVisible();
    await expect(page.locator('[data-testid="filmstrip-panel"]')).toBeVisible();
  });

  test('T2: Group chips visible', async ({ page }) => {
    await page.goto('/');
    await page.click('[data-testid="switch-library"]');
    await expect(page.locator('[data-testid="group-chips"]')).toBeVisible();
  });

  test('T3: Multi-select across Library', async ({ page }) => {
    await page.goto('/');
    const cards = page.locator('[data-testid="image-card"]');
    if (await cards.count() >= 2) {
      await cards.nth(0).click();
      await cards.nth(1).click({ modifiers: ['Control'] });
      await expect(page.locator('[data-testid="multi-select-bar"]')).toBeVisible();
    }
  });

  test('T4: Info panel visible', async ({ page }) => {
    await page.goto('/');
    await page.click('[data-testid="switch-library"]');
    await expect(page.locator('[data-testid="info-panel"]')).toBeVisible();
  });
});
