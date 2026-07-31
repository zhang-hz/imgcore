// frontend/e2e/actions/dialog.ts — 系统对话框相关原语
import { Page, expect } from '@playwright/test';
import { SEL } from '../selectors';

/**
 * 打开文件对话框（open-file 按钮）。
 * 注意：Playwright 无法与原生系统对话框交互；此原语用于验证按钮触发，
 * 实际选文件一律走 file-input 的 setInputFiles（见 files.importFiles）。
 */
export async function openFileDialog(page: Page): Promise<void> {
  await page.locator(SEL.openFileDialog).or(page.locator(SEL.openFile)).first().click();
  // 自检：file-input 存在（隐藏 input 随视图渲染；原生对话框不可断言）
  await expect(page.locator(SEL.fileInput)).toBeAttached();
}

/** 打开文件夹对话框（open-folder 按钮，02 spec 多选流程使用） */
export async function openFolderDialog(page: Page): Promise<void> {
  await page.locator(SEL.openFolder).click();
  // 自检：file-input 存在（隐藏 input 随视图渲染；原生对话框不可断言）
  await expect(page.locator(SEL.fileInput)).toBeAttached();
}
