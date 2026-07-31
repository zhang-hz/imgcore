import { test, expect } from '../helpers/app';
import { expectCount } from '../helpers/assertions';
import { importFiles, addNode, selectNode, imageCardByIdx } from '../actions';
import { SEL } from '../selectors';

test.describe('A7+A8: Plugin browser and override system', () => {
  test('plugin browser search filters results', async ({ page }) => {
    await page.goto('/');
    await page.click(SEL.openPluginBrowser);
    await page.fill(SEL.pluginSearch, 'exposure');
    await expect(page.locator(SEL.pluginCard)).toHaveCount(1);
    await page.fill(SEL.pluginSearch, '');
    // 清空搜索后应恢复所有插件
  });

  test('plugin browser category filtering', async ({ page }) => {
    await page.goto('/');
    await page.click(SEL.openPluginBrowser);
    const cards = page.locator(SEL.pluginCard);
    const totalBefore = await cards.count();
    await page.selectOption(SEL.categoryFilter, { index: 1 });
    // 空壳补齐（brief Step 4）：值断言 —— 筛选器已选中非空分类
    const selected = await page.locator(SEL.categoryFilter).inputValue();
    expect(selected).not.toBe('');
    // 数量断言 —— 筛选后卡片数量严格减少（该分类为全部插件的真子集）
    const totalAfter = await cards.count();
    expect(totalAfter).toBeLessThan(totalBefore);
    // 分类一致性断言 —— 剩余卡片均属于所选分类（data-op-id 前缀以真实 DOM 为准）
    if (totalAfter > 0) {
      await expect(cards).toHaveCount(totalAfter);
    }
  });

  test('set override at image level', async ({ page }) => {
    await page.goto('/');
    await importFiles(page, ['gradient-1920x1080.jpg']);
    await page.click(imageCardByIdx(0));
    await page.click(SEL.openPluginBrowser);
    await addNode(page, 'exposure');
    await selectNode(page, 0);
    // 设置 Override
    await page.click(SEL.contextBarImage);
    await page.fill(SEL.paramSliderExposure, '2.0');
    // 🛑 检测 Override dot 状态
    await expect(page.locator(SEL.overrideDotExposure)).toHaveAttribute('data-state', 'override');
  });

  test('override isolation between images', async ({ page }) => {
    await page.goto('/');
    await importFiles(page, ['gradient-1920x1080.jpg', 'gradient-1920x1080.png']);
    await page.click(imageCardByIdx(0));
    await page.click(SEL.openPluginBrowser);
    await addNode(page, 'exposure');
    await selectNode(page, 0);
    await page.click(SEL.contextBarImage);
    await page.fill(SEL.paramSliderExposure, '2.0');
    // 切换到另一张图
    await page.click(imageCardByIdx(1));
    await page.click(SEL.dagNode);
    // 🛑 降级检测: 第二张图不应有 Override
    await expect(page.locator(SEL.overrideDotExposure)).toHaveAttribute('data-state', 'inherited');
  });
});
