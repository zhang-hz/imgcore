import { test, expect } from '../helpers/app';
import { expectElementVisible, expectCount } from '../helpers/assertions';
import { importFiles, imageCardByIdx } from '../actions';
import { openFileDialog, openFolderDialog } from '../actions';
import { SEL } from '../selectors';

test.describe('A2-A4: File operations, filmstrip, and preview', () => {
  test('open file and verify thumbnail appears in filmstrip', async ({ page }) => {
    await page.goto('/');
    // 通过文件选择器打开图片（原生对话框不可自动化；实际选文件走 file-input）
    await openFileDialog(page);
    await importFiles(page, ['gradient-1920x1080.jpg']);
    await expectCount(page, SEL.imageCard, 1);
  });

  test('click thumbnail updates preview', async ({ page }) => {
    await page.goto('/');
    await importFiles(page, ['gradient-1920x1080.jpg']);
    await page.click(imageCardByIdx(0));
    await expect(page.locator(SEL.previewView)).toBeVisible();
    await expect(page.locator(SEL.previewView)).not.toHaveAttribute('data-state', 'empty');
  });

  test('filmstrip thumbnail size toggle', async ({ page }) => {
    await page.goto('/');
    await page.click(SEL.thumbnailSizeBtn);
    // 验证缩略图尺寸变化
    await expect(page.locator(SEL.filmstrip)).toHaveAttribute('data-size', 'large');
    await page.click(SEL.thumbnailSizeBtn);
    await expect(page.locator(SEL.filmstrip)).toHaveAttribute('data-size', 'medium');
  });

  test('preview zoom controls work', async ({ page }) => {
    await page.goto('/');
    await importFiles(page, ['gradient-1920x1080.jpg']);
    await page.click(imageCardByIdx(0));
    await page.click(SEL.zoomIn);
    await expect(page.locator(SEL.zoomLevel)).not.toHaveText('100%');
    await page.click(SEL.zoomFit);
    await expect(page.locator(SEL.zoomLevel)).toHaveText('Fit');
  });

  test('multi-select images in filmstrip', async ({ page }) => {
    await page.goto('/');
    // 加载多张图片（实际通过 addFiles 模拟）
    await openFolderDialog(page);
    await importFiles(page, ['gradient-1920x1080.jpg', 'gradient-1920x1080.png']);
    await page.click(imageCardByIdx(0));
    await page.keyboard.down('Control');
    await page.click(imageCardByIdx(1));
    await page.keyboard.up('Control');
    await expectCount(page, SEL.imageCardSelected, 2);
    await expect(page.locator(SEL.multiSelectBar)).toBeVisible();
  });
});
