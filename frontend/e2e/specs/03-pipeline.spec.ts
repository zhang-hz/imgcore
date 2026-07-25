import { test, expect } from '../helpers/app';
import { expectCount } from '../helpers/assertions';

test.describe('A5: Pipeline Editor DAG', () => {
  test('drag plugin to DAG canvas creates node', async ({ page }) => {
    await page.goto('/');
    await page.setInputFiles('[data-testid="file-input"]', 'e2e/fixtures/test-images/sample.jpg');
    await page.click('[data-testid="open-plugin-browser"]');
    await expect(page.locator('[data-testid="plugin-browser"]')).toBeVisible();
    await page.dragAndDrop(
      '[data-testid="plugin-card-exposure"]',
      '[data-testid="dag-canvas"]'
    );
    await expectCount(page, '[data-testid="dag-node"]', 1);
  });

  test('select node shows parameter panel', async ({ page }) => {
    await page.goto('/');
    await page.click('[data-testid="open-plugin-browser"]');
    await page.dragAndDrop(
      '[data-testid="plugin-card-exposure"]',
      '[data-testid="dag-canvas"]'
    );
    await page.click('[data-testid="dag-node"]');
    await expect(page.locator('[data-testid="parameter-panel"]')).toBeVisible();
    await expect(page.locator('[data-testid="plugin-header"]')).toContainText('Exposure');
  });

  test('delete node removes it from canvas', async ({ page }) => {
    await page.goto('/');
    await page.click('[data-testid="open-plugin-browser"]');
    await page.dragAndDrop('[data-testid="plugin-card-exposure"]', '[data-testid="dag-canvas"]');
    await expectCount(page, '[data-testid="dag-node"]', 1);
    await page.click('[data-testid="dag-node"]');
    await page.keyboard.press('Delete');
    await expectCount(page, '[data-testid="dag-node"]', 0);
  });

  test('connect two nodes creates edge', async ({ page }) => {
    await page.goto('/');
    await page.click('[data-testid="open-plugin-browser"]');
    await page.dragAndDrop('[data-testid="plugin-card-exposure"]', '[data-testid="dag-canvas"]');
    await page.dragAndDrop('[data-testid="plugin-card-tone-curve"]', '[data-testid="dag-canvas"]');
    // 从节点0输出口拖到节点1输入口
    await page.dragAndDrop(
      '[data-testid="dag-node"]:first-child [data-testid="output-handle"]',
      '[data-testid="dag-node"]:last-child [data-testid="input-handle"]'
    );
    await expectCount(page, '[data-testid="dag-edge"]', 1);
  });

  test('undo and redo pipeline operations', async ({ page }) => {
    await page.goto('/');
    await page.click('[data-testid="open-plugin-browser"]');
    await page.dragAndDrop('[data-testid="plugin-card-exposure"]', '[data-testid="dag-canvas"]');
    await expectCount(page, '[data-testid="dag-node"]', 1);
    await page.click('[data-testid="undo-button"]');
    await expectCount(page, '[data-testid="dag-node"]', 0);
    await page.click('[data-testid="redo-button"]');
    await expectCount(page, '[data-testid="dag-node"]', 1);
  });
});
