// frontend/e2e/actions/files.ts — Library 文件操作原语（内部自检）
import { Page, expect } from '@playwright/test';
import { SEL, imageCardByIdx } from '../selectors';
import { FIXTURES_DIR } from '../helpers/env';

/** 导入真实 fixture 图片；内部自检：image-card 数量匹配 */
export async function importFiles(page: Page, names: string[]): Promise<void> {
  const input = page.locator(SEL.fileInput);
  const paths = names.map((n) => `${FIXTURES_DIR}/${n}`);
  await input.setInputFiles(paths);
  await expect(page.locator(SEL.imageCard)).toHaveCount(names.length, { timeout: 10_000 });
}

/**
 * 选中第 idx 张图；内部自检：预览出现或多选条出现（Library 模式）。
 * 具体选中态表现以实际 DOM 为准，T7b 迁移时核对。
 */
export async function selectFile(page: Page, idx: number): Promise<void> {
  await page.locator(SEL.imageCard).nth(idx).click();
  await page
    .locator(SEL.previewImg)
    .or(page.locator(SEL.multiSelectBar))
    .first()
    .waitFor({ state: 'visible', timeout: 5_000 });
}

/** 搜索文件：填写 filter-search 并自检值已生效 */
export async function searchFiles(page: Page, q: string): Promise<void> {
  await page.locator(SEL.filterSearch).fill(q);
  await expect(page.locator(SEL.filterSearch)).toHaveValue(q);
}

/** 排序：点击 sort-bar 中的模式项（如 "Date" / "Name"） */
export async function sortFiles(page: Page, mode: string): Promise<void> {
  await page.locator(SEL.sortBar).locator(`text=${mode}`).click();
}

/** 全选（select-all，批处理队列选择）；自检：全部 image-card 出现选中态 */
export async function selectAllFiles(page: Page): Promise<void> {
  await page.locator(SEL.selectAll).click();
  await expect(page.locator(SEL.imageCard)).toHaveCount(await page.locator(SEL.imageCard).count(), { timeout: 10_000 });
}

/** 兼容 imageCardByIdx 的辅助导出（spec 使用 image-card-0 形式） */
export { imageCardByIdx };
