import { test, expect } from '../helpers/app';
import { expectValue } from '../helpers/assertions';
import { addNode, selectNode } from '../actions';
import { SEL } from '../selectors';

test.describe('A6+B1: Parameter panel and schema validation', () => {
  test('adjust slider and verify value', async ({ page, watchdog }) => {
    await page.goto('/');
    await page.click(SEL.openPluginBrowser);
    await addNode(page, 'exposure');
    await selectNode(page, 0);
    const slider = page.locator(SEL.paramSliderExposure);
    await slider.fill('1.5');
    await expect(slider).toHaveValue('1.5');
    // 🛑 降级检测
    await watchdog.expectSliderUpdatesPreview(
      SEL.paramSliderExposure,
      SEL.previewImg,
      '1.5'
    );
  });

  test('slider out of range is clamped with indicator', async ({ page }) => {
    await page.goto('/');
    await page.click(SEL.openPluginBrowser);
    await addNode(page, 'exposure');
    await selectNode(page, 0);
    await page.fill(SEL.paramSliderExposure, '999');
    // 🛑 降级检测: 必须有裁剪指示
    await expect(page.locator(SEL.paramClampedIndicator)).toBeVisible();
    const val = await page.inputValue(SEL.paramSliderExposure);
    expect(Number(val)).toBeLessThanOrEqual(5.0);
  });

  test('enum dropdown selection', async ({ page }) => {
    await page.goto('/');
    await page.click(SEL.openPluginBrowser);
    await addNode(page, 'white-balance');
    await selectNode(page, 0);
    await page.selectOption(SEL.paramEnumWhiteBalance, 'daylight');
    await expectValue(page, SEL.paramEnumWhiteBalance, 'daylight');
  });

  test('boolean toggle', async ({ page }) => {
    await page.goto('/');
    await page.click(SEL.openPluginBrowser);
    await addNode(page, 'contrast');
    await selectNode(page, 0);
    await page.click(SEL.paramBoolEnabled);
    await expect(page.locator(SEL.paramBoolEnabled)).toBeChecked();
  });

  test('no node selected shows empty state', async ({ page }) => {
    await page.goto('/');
    await expect(page.locator(SEL.parameterPanelEmpty)).toBeVisible();
  });
});
