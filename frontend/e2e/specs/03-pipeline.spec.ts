import { test, expect } from '../helpers/app';
import { expectCount } from '../helpers/assertions';
import { importFiles, addNode, selectNode } from '../actions';
import { SEL } from '../selectors';

test.describe('A5: Pipeline Editor DAG', () => {
  test('drag plugin to DAG canvas creates node', async ({ page }) => {
    await page.goto('/');
    await importFiles(page, ['gradient-1920x1080.jpg']);
    await page.click(SEL.openPluginBrowser);
    await expect(page.locator(SEL.pluginBrowser)).toBeVisible();
    await addNode(page, 'exposure');
  });

  test('select node shows parameter panel', async ({ page }) => {
    await page.goto('/');
    await page.click(SEL.openPluginBrowser);
    await addNode(page, 'exposure');
    await selectNode(page, 0);
    await expect(page.locator(SEL.pluginHeader)).toContainText('Exposure');
  });

  test('delete node removes it from canvas', async ({ page }) => {
    await page.goto('/');
    await page.click(SEL.openPluginBrowser);
    await addNode(page, 'exposure');
    await expectCount(page, SEL.dagNode, 1);
    await page.locator(SEL.dagNode).click();
    await page.keyboard.press('Delete');
    await expectCount(page, SEL.dagNode, 0);
  });

  test('connect two nodes creates edge', async ({ page }) => {
    await page.goto('/');
    await page.click(SEL.openPluginBrowser);
    await addNode(page, 'exposure');
    await addNode(page, 'tone-curve');
    // 从节点0输出口拖到节点1输入口
    await page.dragAndDrop(SEL.dagNodeFirstOutputHandle, SEL.dagNodeLastInputHandle);
    await expectCount(page, SEL.dagEdge, 1);
  });

  test('undo and redo pipeline operations', async ({ page }) => {
    await page.goto('/');
    await page.click(SEL.openPluginBrowser);
    await addNode(page, 'exposure');
    await expectCount(page, SEL.dagNode, 1);
    await page.click(SEL.undoButton);
    await expectCount(page, SEL.dagNode, 0);
    await page.click(SEL.redoButton);
    await expectCount(page, SEL.dagNode, 1);
  });
});
