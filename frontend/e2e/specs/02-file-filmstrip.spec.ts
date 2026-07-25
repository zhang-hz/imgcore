import { test, expect } from '../helpers/app';
import { expectElementVisible, expectCount } from '../helpers/assertions';

test.describe('A2-A4: File operations, filmstrip, and preview', () => {
  test('open file and verify thumbnail appears in filmstrip', async ({ page }) => {
    await page.goto('/');
    // 通过文件选择器打开图片
    await page.click('[data-testid="open-file"]');
    // 模拟文件选择（通过 file input）
    await page.setInputFiles('[data-testid="file-input"]', 'e2e/fixtures/test-images/sample.jpg');
    await expectCount(page, '[data-testid="image-card"]', 1);
  });

  test('click thumbnail updates preview', async ({ page }) => {
    await page.goto('/');
    await page.setInputFiles('[data-testid="file-input"]', 'e2e/fixtures/test-images/sample.jpg');
    await page.click('[data-testid="image-card-0"]');
    await expect(page.locator('[data-testid="preview-view"]')).toBeVisible();
    await expect(page.locator('[data-testid="preview-view"]')).not.toHaveAttribute('data-state', 'empty');
  });

  test('filmstrip thumbnail size toggle', async ({ page }) => {
    await page.goto('/');
    await page.click('[data-testid="thumbnail-size-btn"]');
    // 验证缩略图尺寸变化
    await expect(page.locator('[data-testid="filmstrip"]')).toHaveAttribute('data-size', 'large');
    await page.click('[data-testid="thumbnail-size-btn"]');
    await expect(page.locator('[data-testid="filmstrip"]')).toHaveAttribute('data-size', 'medium');
  });

  test('preview zoom controls work', async ({ page }) => {
    await page.goto('/');
    await page.setInputFiles('[data-testid="file-input"]', 'e2e/fixtures/test-images/sample.jpg');
    await page.click('[data-testid="image-card-0"]');
    await page.click('[data-testid="zoom-in"]');
    await expect(page.locator('[data-testid="zoom-level"]')).not.toHaveText('100%');
    await page.click('[data-testid="zoom-fit"]');
    await expect(page.locator('[data-testid="zoom-level"]')).toHaveText('Fit');
  });

  test('multi-select images in filmstrip', async ({ page }) => {
    await page.goto('/');
    // 加载多张图片（实际通过 addFiles 模拟）
    await page.click('[data-testid="open-folder"]');
    await page.setInputFiles('[data-testid="file-input"]', [
      'e2e/fixtures/test-images/sample.jpg',
      'e2e/fixtures/test-images/sample2.jpg',
    ]);
    await page.click('[data-testid="image-card-0"]');
    await page.keyboard.down('Control');
    await page.click('[data-testid="image-card-1"]');
    await page.keyboard.up('Control');
    await expectCount(page, '[data-testid="image-card"].selected', 2);
    await expect(page.locator('[data-testid="multi-select-bar"]')).toBeVisible();
  });
});
