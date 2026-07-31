// frontend/e2e/actions/preset.ts — 管道预设保存/加载原语
// 注：save-preset / preset-name-input / preset-confirm / load-preset / preset-item
// 在现有 spec 与前端 DOM 中未出现 [UNVERIFIED]，T7b 迁移时按真实 DOM 核对调整。
import { Page, expect } from '@playwright/test';
import { SEL } from '../selectors';

/** [UNVERIFIED] 将当前管道保存为预设 */
export async function savePreset(page: Page, name: string): Promise<void> {
  await page.locator(SEL.savePreset).click();
  const input = page.locator(SEL.presetNameInput);
  await expect(input).toBeVisible({ timeout: 5_000 });
  await input.fill(name);
  await page.locator(SEL.presetConfirm).click();
}

/** [UNVERIFIED] 加载指定名称的预设；自检：预设项出现选中态（以实际 DOM 为准） */
export async function loadPreset(page: Page, name: string): Promise<void> {
  await page.locator(SEL.loadPreset).click();
  const item = page.locator(SEL.presetItem).filter({ hasText: name });
  await item.click();
  await expect(item).toBeVisible();
}
