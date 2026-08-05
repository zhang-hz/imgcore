// frontend/e2e/specs/05-plugin-override.spec.ts — A7+A8: 插件浏览器与覆盖系统
// 迁移说明（真实 DOM）：
//  - 插件浏览器在 Develop 视图常驻；搜索按 display_name/id 过滤（真实行为）
//  - 无 category-filter 控件（产品差距，见 report）——以搜索替代分类过滤
//  - override：ContextBar 的 Override ToggleButton（override-toggle）→ 覆盖模式下
//    参数改动进入 override store → ParamRow 显示 OverrideDot（override-dot）
// 审计 F25：setParam 的"解除输入禁用"hack 已移除（actions/pipeline.ts）——
// P1-F1（审计 F03）修复后覆盖模式下参数行真实可编辑（编辑即创建覆盖），
// 本测试即真实用户路径（开启 Override 后编辑参数）。
import { describe, it, expect } from 'vitest';
import { page, expectVisible, expectCount, expectPoll } from '../helpers/session';
import { importFiles, selectFile, clearLibrary, addNode, selectNode, setParam, paramValue, wireExecutablePipeline, clearPipelineGraph } from '../actions';
import { jsClick } from '../helpers/ui';
import { SEL } from '../selectors';

describe('A7+A8: Plugin browser and override system', () => {
  it('plugin browser search filters results', async () => {
    await expectVisible(page, SEL.pluginBrowser, 10_000);
    // 清空可能的残留搜索（前序失败恢复）
    await page.locator(SEL.pluginSearch).locator('input').fill('');
    await page.wait(600);
    await expectCount(page, SEL.pluginCard, 10);
    await page.locator(SEL.pluginSearch).locator('input').fill('exposure');
    await page.wait(800);
    await expectCount(page, SEL.pluginCard, 1);
    await page.locator(SEL.pluginSearch).locator('input').fill('');
    await page.wait(800);
    await expectCount(page, SEL.pluginCard, 10);
  });

  it('plugin browser lists all builtin operators with display names', async () => {
    await expectCount(page, SEL.pluginCard, 10);
    const texts = await page.evaluate(() =>
      Array.from(document.querySelectorAll("[data-testid=\"plugin-card\"]")).map((el) => (el.textContent ?? '').trim()));
    for (const name of ['Exposure', 'Tone Curve', 'Levels', 'White Balance', 'Contrast', 'Crop / Rotate / Flip']) {
      expect(texts.some((t) => t.includes(name))).toBe(true);
    }
  });

  it('set override at image level shows override dot', async () => {
    await clearLibrary(page);
    await clearPipelineGraph(page); // 审计 F25：清空 DAG（残留节点致 evaluate_error）
    await importFiles(page, ['gradient-1920x1080.jpg']);
    await selectFile(page, 0); // 自动切 Develop
    await addNode(page, 'exposure');
    await wireExecutablePipeline(page, 1); // 审计 F25：参数变更触发预览渲染，需 input 节点
    await selectNode(page, 1); // 选中 exposure（input 节点最后添加，倒数第二）
    // 进入覆盖模式（ContextBar Override toggle）
    await jsClick(page, SEL.overrideToggle);
    await page.wait(500);
    await setParam(page, 'ev', 2.0);
    await expectPoll(
      () => page.locator(SEL.overrideDot).count(),
      (n) => n >= 1,
      5_000,
    );
    // 值在 override store 中生效
    const v = await paramValue(page, 'ev');
    expect(Number(v)).toBeCloseTo(2.0, 2);
  });

  it('override isolation between images', async () => {
    await clearLibrary(page);
    await clearPipelineGraph(page); // 审计 F25：清空 DAG（残留节点致 evaluate_error）
    await importFiles(page, ['gradient-1920x1080.jpg', 'gradient-1920x1080.png']);
    await selectFile(page, 0);
    await addNode(page, 'exposure');
    await wireExecutablePipeline(page, 1); // 审计 F25：参数变更触发预览渲染，需 input 节点
    await selectNode(page, 1); // 选中 exposure（input 节点最后添加，倒数第二）
    // 确保 override 处于 ON（前一测试遗留 ON 态——ToggleButton 再点一次会 OFF）
    await page.evaluate(() => {
      const t = document.querySelector("[data-testid=\"override-toggle\"]") as HTMLElement | null;
      if (t && t.getAttribute('aria-pressed') !== 'true') t.click();
    });
    await page.wait(500);
    await setParam(page, 'ev', 2.0);
    await expectPoll(
      () => page.locator(SEL.overrideDot).count(),
      (n) => n >= 1,
      5_000,
    );
    // 切换到第二张图：override 不泄漏（inherited → 无 dot）
    // 注：参数输入值仍显示 override 值（node.params 为节点级共享，产品差距见 report）
    await selectFile(page, 1);
    await page.wait(800);
    await expectCount(page, SEL.overrideDot, 0);
  });
});
