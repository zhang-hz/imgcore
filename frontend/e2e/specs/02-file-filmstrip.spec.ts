// frontend/e2e/specs/02-file-filmstrip.spec.ts — A2-A4: 文件操作 / 胶片条 / 预览
// 迁移说明（真实 DOM）：
//  - 无 file-input / open-file / thumbnail-size-btn：导入走 files_add IPC（importFiles），
//    缩略图尺寸切换控件不存在（产品差距，见 report）
//  - 选中图片即自动切 Develop（selectFile 行为，cycle-1 T1 同）
import { describe, it, expect } from 'vitest';
import { page, expectVisible, expectCount, expectText, expectPoll } from '../helpers/session';
import { expectCountOf } from '../helpers/assertions';
import { importFiles, selectFile, clearLibrary, searchFiles } from '../actions';
import { jsClick, inputValue } from '../helpers/ui';
import { SEL } from '../selectors';

describe('A2-A4: File operations, filmstrip, and preview', () => {
  it('import image and verify thumbnail appears in filmstrip', async () => {
    await clearLibrary(page);
    await importFiles(page, ['gradient-1920x1080.jpg']);
    await expectCountOf(page, SEL.imageCard, 1);
    await expectText(page, SEL.fileCount, '1 images');
  });

  it('click thumbnail switches to Develop and shows preview canvas', async () => {
    await clearLibrary(page);
    await importFiles(page, ['gradient-1920x1080.jpg']);
    await selectFile(page, 0);
    // selectFile 自动切 Develop（真实行为）
    await expectText(page, SEL.statusMode, 'Develop');
    await expectVisible(page, SEL.previewCanvas);
    await expectCount(page, SEL.previewEmpty, 0);
  });

  it('filmstrip filter search filters images', async () => {
    await clearLibrary(page);
    await importFiles(page, ['gradient-1920x1080.jpg', 'gradient-1920x1080.png']);
    await jsClick(page, SEL.switchLibrary);
    await searchFiles(page, 'gradient-1920x1080.jpg');
    await page.wait(800);
    const afterJpg = await page.locator(SEL.imageCard).count();
    expect(afterJpg).toBeGreaterThanOrEqual(1);
    expect(afterJpg).toBeLessThan(2); // 精确匹配单文件（库干净时）
    await searchFiles(page, 'zzz-no-match');
    await page.wait(800);
    await expectCount(page, SEL.imageCard, 0);
  });

  it('preview zoom controls work', async () => {
    await clearLibrary(page);
    await importFiles(page, ['gradient-1920x1080.jpg']);
    await selectFile(page, 0);
    await expectVisible(page, SEL.previewCanvas);
    await jsClick(page, SEL.zoomIn);
    await expectPoll(
      () => page.locator(SEL.previewCanvas).text(),
      (t) => t.includes('125%'),
      5_000,
    );
    // fit 模式不改变 zoom 数值（徽标仍显示当前 zoom）；用 zoom-out 回到 100%
    await jsClick(page, SEL.zoomOut);
    await expectPoll(
      () => page.locator(SEL.previewCanvas).text(),
      (t) => t.includes('100%'),
      5_000,
    );
  });

  it('multi-select images in filmstrip', async () => {
    await clearLibrary(page);
    await importFiles(page, ['gradient-1920x1080.jpg', 'gradient-1920x1080.png']);
    await jsClick(page, SEL.switchLibrary);
    // ctrl+单击多选（真实 ImageCard 多选路径：e.ctrlKey 判定）。
    // 首击会触发视图切换重渲染 → 第二击必须重新查询 DOM（同一 evaluate 内引用会脱离）
    await jsClick(page, SEL.imageCard);
    await page.wait(800);
    await page.evaluate(() => {
      const el = document.querySelectorAll("[data-testid=\"image-card\"]")[1] as HTMLElement | undefined;
      el?.dispatchEvent(new MouseEvent('click', { bubbles: true, cancelable: true, view: window, ctrlKey: true }));
    });
    await page.wait(800);
    await expectVisible(page, SEL.multiSelectBar);
    await expectText(page, SEL.selectionCount, '2 selected');
  });
});
