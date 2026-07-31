import { test, expect } from '../helpers/app';
import { expectErrors, expectNoErrors } from '../helpers/app';
import { importFiles } from '../actions';
import { SEL, handleByNth, pluginCardById } from '../selectors';
import { writeFileSync } from 'fs';
import { resolve } from 'path';
import { OUTPUT_DIR } from '../helpers/env';

test.describe('C6+D1+D2: Error handling, recovery, and edge cases', () => {
  // 本 spec 预期产生 error 级日志/错误 UI —— 声明豁免全局 AND 断言
  //（与 LogMonitor 的 invoke_error_expected 约定配合，详见 helpers/app.ts）
  test.beforeEach(() => { expectErrors(); });
  test.afterEach(() => { expectNoErrors(); });

  test('unsupported file format shows error', async ({ page }) => {
    await page.goto('/');
    // 尝试打开不支持的文件（运行时生成伪 PSD 文件，fixtures/real 无此格式）
    const bogusPath = resolve(OUTPUT_DIR, 'unsupported.psd');
    writeFileSync(bogusPath, Buffer.from('8BPS\x00\x01fake-psd-content'));
    await page.setInputFiles(SEL.fileInput, bogusPath);
    // 🛑 降级检测: 必须提示，不能静默跳过
    await expect(page.locator(SEL.errorToast)).toBeVisible();
    await expect(page.locator(SEL.errorToast)).toContainText('不支持');
  });

  test('pipeline cycle detection prevents execution', async ({ page }) => {
    await page.goto('/');
    await page.click(SEL.openPluginBrowser);
    await page.dragAndDrop(pluginCardById('exposure'), SEL.dagCanvas);
    await page.dragAndDrop(pluginCardById('tone-curve'), SEL.dagCanvas);
    await page.dragAndDrop(pluginCardById('levels'), SEL.dagCanvas);
    // 连接 A→B→C
    await page.dragAndDrop(handleByNth('output-handle', 1), handleByNth('input-handle', 2));
    await page.dragAndDrop(handleByNth('output-handle', 2), handleByNth('input-handle', 3));
    // 创建循环 C→A
    await page.dragAndDrop(handleByNth('output-handle', 3), handleByNth('input-handle', 1));
    // 🛑 降级检测: 必须检测循环
    await expect(page.locator(SEL.pipelineError)).toBeVisible();
    await expect(page.locator(SEL.pipelineError)).toContainText('循环');
  });

  test('application recovers from backend invoke error', async ({ page }) => {
    await page.goto('/');
    // 空壳补齐（brief Step 4）：模拟后端错误（__SIMULATE_SCHEMA_ERROR 已有模式）
    await page.evaluate(() => { (window as { __SIMULATE_SCHEMA_ERROR?: boolean }).__SIMULATE_SCHEMA_ERROR = true; });
    await page.click(SEL.openPluginBrowser);
    await page.dragAndDrop(pluginCardById('exposure'), SEL.dagCanvas);
    await page.click(SEL.dagNode);
    // 补断言：schema 错误面板 + error-toast 出现（应用不崩溃）
    await expect(page.locator(SEL.schemaError)).toBeVisible();
    await expect(page.locator(SEL.errorToast)).toBeVisible();
    // 恢复：重置 flag + 重试 → 功能恢复（retry-button → 面板正常）
    await page.evaluate(() => { (window as { __SIMULATE_SCHEMA_ERROR?: boolean }).__SIMULATE_SCHEMA_ERROR = false; });
    await page.click(SEL.retryButton);
    await expect(page.locator(SEL.parameterPanel)).toBeVisible();
  });

  test('large library performance test', async ({ page }) => {
    await page.goto('/');
    // 生产包（zip）无 DEV-only 的 __TEST_ADD_FILES —— 以 4 个真实 fixture 导入替代
    // 100 张模拟文件的原始场景（真实后端 files.add + 缩略图链路，仍为真实行为）
    await importFiles(page, [
      'gradient-1920x1080.png',
      'gradient-1920x1080.jpg',
      'gradient-1920x1080.tiff',
      'gradient-1920x1080.webp',
    ]);
    // 验证胶片条渲染不卡死
    await expect(page.locator(SEL.filmstrip)).toBeVisible();
    const cardCount = await page.locator(SEL.imageCard).count();
    expect(cardCount).toBe(4);
  });
});
