import { test, expect } from '../helpers/app';
import { expectCount } from '../helpers/assertions';

test.describe('A9+B4: Batch processing', () => {
  test('batch mode shows empty queue', async ({ page }) => {
    await page.goto('/');
    await page.click('[data-testid="switch-batch"]');
    await expect(page.locator('[data-testid="batch-queue-empty"]')).toBeVisible();
  });

  test('start batch without pipeline shows error', async ({ page }) => {
    await page.goto('/');
    await page.setInputFiles('[data-testid="file-input"]', 'e2e/fixtures/test-images/sample.jpg');
    await page.click('[data-testid="switch-batch"]');
    await page.click('[data-testid="start-batch"]');
    await expect(page.locator('[data-testid="batch-error"]')).toBeVisible();
    await expect(page.locator('[data-testid="batch-status"]')).toContainText('Blocked');
  });

  test('batch progress updates correctly', async ({ page }) => {
    await page.goto('/');
    await page.click('[data-testid="open-plugin-browser"]');
    await page.dragAndDrop('[data-testid="plugin-card-exposure"]', '[data-testid="dag-canvas"]');
    await page.setInputFiles('[data-testid="file-input"]', [
      'e2e/fixtures/test-images/sample.jpg',
      'e2e/fixtures/test-images/sample2.jpg',
    ]);
    await page.click('[data-testid="switch-batch"]');
    await page.click('[data-testid="select-all"]');
    await page.fill('[data-testid="output-path"]', '/tmp/imgcore-test-output');
    await page.click('[data-testid="start-batch"]');
    await expect(page.locator('[data-testid="progress-bar"]')).toBeVisible();
    // 等待完成
    await page.waitForSelector('[data-testid="batch-done"]', { timeout: 30000 });
    await expect(page.locator('[data-testid="batch-summary"]')).toContainText('completed');
    await expect(page.locator('[data-testid="batch-log"]')).toBeVisible();
  });

  test('batch log level filtering', async ({ page }) => {
    await page.goto('/');
    await page.click('[data-testid="switch-batch"]');
    await page.click('[data-testid="log-filter"]');
    await page.selectOption('[data-testid="log-filter"]', 'error');
    // 只显示 error 级别日志
  });

  test('batch with invalid output path shows error', async ({ page }) => {
    await page.goto('/');
    await page.click('[data-testid="open-plugin-browser"]');
    await page.dragAndDrop('[data-testid="plugin-card-exposure"]', '[data-testid="dag-canvas"]');
    await page.setInputFiles('[data-testid="file-input"]', 'e2e/fixtures/test-images/sample.jpg');
    await page.click('[data-testid="switch-batch"]');
    await page.click('[data-testid="select-all"]');
    await page.fill('[data-testid="output-path"]', '/nonexistent/path/');
    await page.click('[data-testid="start-batch"]');
    await expect(page.locator('[data-testid="batch-error"]')).toBeVisible();
  });
});
