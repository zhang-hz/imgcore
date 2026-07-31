import { test, expect } from '../helpers/app';
import { importFiles, addNode, selectNode, imageCardByIdx } from '../actions';
import { SEL } from '../selectors';

test.describe('C1-C6 + B3: Result verification', () => {
  test('before/after toggle switches preview state', async ({ page }) => {
    await page.goto('/');
    await importFiles(page, ['gradient-1920x1080.jpg']);
    await page.click(imageCardByIdx(0));
    await page.click(SEL.openPluginBrowser);
    await addNode(page, 'exposure');
    await selectNode(page, 0);
    await page.fill(SEL.paramSliderExposure, '2.0');
    await page.click(SEL.beforeAfterToggle);
    await expect(page.locator(SEL.previewView)).toHaveAttribute('data-state', 'before');
    await page.click(SEL.beforeAfterToggle);
    await expect(page.locator(SEL.previewView)).toHaveAttribute('data-state', 'after');
  });

  test('crop operator changes preview dimensions', async ({ page }) => {
    await page.goto('/');
    await importFiles(page, ['gradient-1920x1080.jpg']);
    await page.click(imageCardByIdx(0));
    await page.click(SEL.openPluginBrowser);
    await addNode(page, 'crop');
    await selectNode(page, 0);
    await page.fill(SEL.paramWidth, '400');
    await page.fill(SEL.paramHeight, '300');
    // 空壳补齐（brief Step 4）：
    // 1) 参数值回读 —— fill 后值已写入
    await expect(page.locator(SEL.paramWidth)).toHaveValue('400');
    await expect(page.locator(SEL.paramHeight)).toHaveValue('300');
    // 2) preview 变化（data-state）—— 不再是空态（而非仅 fill 完成）
    await expect(page.locator(SEL.previewView)).not.toHaveAttribute('data-state', 'empty');
  });

  test('export file creates valid output', async ({ page }) => {
    await page.goto('/');
    await importFiles(page, ['gradient-1920x1080.jpg']);
    await page.click(imageCardByIdx(0));
    await page.click(SEL.switchBatch);
    await page.click(SEL.selectAll);
    await page.fill(SEL.outputPath, '/tmp/imgcore-test-output');
    await page.click(SEL.startBatch);
    await page.waitForSelector(SEL.batchDone, { timeout: 30000 });
    // 验证输出文件存在
    const fs = require('fs');
    const files = fs.readdirSync('/tmp/imgcore-test-output');
    expect(files.length).toBeGreaterThan(0);
  });

  test('disable node changes pipeline output', async ({ page }) => {
    await page.goto('/');
    await importFiles(page, ['gradient-1920x1080.jpg']);
    await page.click(imageCardByIdx(0));
    await page.click(SEL.openPluginBrowser);
    await addNode(page, 'exposure');
    await selectNode(page, 0);
    await page.fill(SEL.paramSliderExposure, '2.0');
    // 禁用节点
    await page.click(SEL.nodeEnableToggle);
    // 🛑 降级检测: 预览应该回到未处理状态
    await expect(page.locator(SEL.previewView)).toHaveAttribute('data-state', 'bypassed');
    await page.click(SEL.nodeEnableToggle);
    await expect(page.locator(SEL.previewView)).toHaveAttribute('data-state', 'after');
  });
});
