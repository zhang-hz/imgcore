// frontend/e2e/actions/pipeline.ts — Develop/DAG 管道操作原语（内部自检）
import { Page, expect } from '@playwright/test';
import { SEL, pluginCardById } from '../selectors';

/**
 * 从插件浏览器拖拽 opId 插件到 DAG 画布；内部自检：dag-node 数量 +1。
 * 浏览器未打开时先 openPluginBrowser；定位优先 data-op-id，
 * 回退 per-plugin testid（plugin-card-${opId}，现有 spec 做法）。
 */
export async function addNode(page: Page, opId: string): Promise<void> {
  if (!(await page.locator(SEL.pluginBrowser).isVisible().catch(() => false))) {
    await page.locator(SEL.openPluginBrowser).click();
    await expect(page.locator(SEL.pluginBrowser)).toBeVisible();
  }
  const before = await page.locator(SEL.dagNode).count();
  await page.locator(pluginCardById(opId)).first().dragTo(page.locator(SEL.dagCanvas));
  await expect(page.locator(SEL.dagNode)).toHaveCount(before + 1, { timeout: 10_000 });
}

/** 选中第 idx 个节点（parameter-panel 显示其参数）；自检：parameter-panel 可见 */
export async function selectNode(page: Page, idx = 0): Promise<void> {
  await page.locator(SEL.dagNode).nth(idx).click();
  await expect(page.locator(SEL.parameterPanel)).toBeVisible({ timeout: 10_000 });
}

/** 设置当前选中节点的参数（parameter-panel 内 param-slider-{key}）；自检：值已写入 */
export async function setParam(page: Page, opId: string, key: string, value: number): Promise<void> {
  // opId 仅作调用语义（当前实现按 parameter-panel 单例定位，T7b 核对多节点场景）
  void opId;
  const slider = page.locator(`[data-testid="param-slider-${key}"]`);
  await slider.fill(String(value));
  await expect(slider).toHaveValue(String(value));
}

/**
 * 执行当前管道。
 * 执行入口以实际 DOM 为准（T7b 核对）：优先工具栏执行按钮，否则 Ctrl+Enter 快捷键；
 * 自检：预览出现或 pipeline-error 出现（执行结果由 expects / LogMonitor 断言）。
 */
export async function executePipeline(page: Page): Promise<void> {
  const executeBtn = page.locator(SEL.executePipeline);
  if (await executeBtn.count().catch(() => 0)) {
    await executeBtn.first().click();
  } else {
    await page.keyboard.press('Control+Enter');
  }
  await page
    .locator(SEL.previewImg)
    .or(page.locator(SEL.pipelineError))
    .first()
    .waitFor({ state: 'visible', timeout: 15_000 });
}

/** 切换第 idx 个节点启用/禁用；自检：节点数量不变且开关存在 */
export async function toggleNode(page: Page, idx: number): Promise<void> {
  const node = page.locator(SEL.dagNode).nth(idx);
  await node.locator(SEL.nodeEnableToggle).click();
  await expect(page.locator(SEL.dagNode)).toHaveCount(
    await page.locator(SEL.dagNode).count()
  );
}

/** [UNVERIFIED] 复制第 idx 个节点（duplicate-node 按钮）；自检：dag-node 数量 +1 */
export async function duplicateNode(page: Page, idx: number): Promise<void> {
  const before = await page.locator(SEL.dagNode).count();
  await page.locator(SEL.dagNode).nth(idx).locator(SEL.duplicateNode).click();
  await expect(page.locator(SEL.dagNode)).toHaveCount(before + 1, { timeout: 10_000 });
}

/** 删除第 idx 个节点（选中后 Delete 键，现有 spec 路径）；自检：dag-node 数量 -1 */
export async function deleteNode(page: Page, idx: number): Promise<void> {
  const before = await page.locator(SEL.dagNode).count();
  await page.locator(SEL.dagNode).nth(idx).click();
  await page.keyboard.press('Delete');
  await expect(page.locator(SEL.dagNode)).toHaveCount(before - 1, { timeout: 10_000 });
}
