// frontend/e2e/specs/gui-v2.spec.ts — GUI V2: 核心布局与模式切换（迁移至 vitest + WebDriver）
import { describe, it, expect } from 'vitest';
import { page, expectVisible, expectText, expectPoll, expectCount } from '../helpers/session';
import { jsClick } from '../helpers/ui';
import { SEL } from '../selectors';

describe('GUI V2: Core Layout and Mode Switching', () => {
  it('mode switching renders correct layouts', async () => {
    await expectVisible(page, SEL.titlebar, 15_000);
    await jsClick(page, SEL.switchLibrary);
    await expectText(page, SEL.statusMode, 'Library');
    await expectVisible(page, SEL.libraryView);

    await jsClick(page, SEL.switchDevelop);
    await expectText(page, SEL.statusMode, 'Develop');
    await expectVisible(page, SEL.developView);

    await jsClick(page, SEL.switchBatch);
    await expectText(page, SEL.statusMode, 'Batch');
    await expectVisible(page, SEL.batchView);
    await expectVisible(page, SEL.batchQueue);
  });

  it('TitleBar shows mode switch and backend indicator', async () => {
    await expectVisible(page, SEL.titlebar, 15_000);
    await expectText(page, SEL.appTitle, 'PhotoPipeline');
    await expectVisible(page, SEL.modeSwitch);
    await expectVisible(page, SEL.switchLibrary);
    await expectVisible(page, SEL.switchDevelop);
    await expectVisible(page, SEL.switchBatch);
    await expectVisible(page, SEL.backendIndicator);
    await expectVisible(page, SEL.settingsButton);
    // 后端已连接（真实 ping 链路）
    await expectText(page, SEL.backendLabel, 'Connected');
  });

  it('Filmstrip shows image list or empty state', async () => {
    await jsClick(page, SEL.switchLibrary);
    await expectVisible(page, SEL.filmstripPanel);
    // 库可能为空或有文件：任一真实状态
    const hasList = await page.locator(SEL.filmstripList).count();
    const hasEmpty = await page.locator(SEL.filmstripListEmpty).count();
    expect(hasList + hasEmpty).toBeGreaterThan(0);
  });

  it('Settings dialog opens and shows tabs', async () => {
    await jsClick(page, SEL.settingsButton);
    await expectVisible(page, SEL.settingsDialog, 10_000);
    // 注：WebKitWebDriver isDisplayed 对 Fluent Tab 元素间歇性返回 false（实测
    // rect 78x44、visibility visible 但 isDisplayed=false）——以存在性+非零尺寸断言
    await expectPoll(
      () => page.evaluate(() => {
        const el = document.querySelector("[data-testid=\"settings-tab-general\"]");
        if (!el) return 0;
        const r = el.getBoundingClientRect();
        return r.width > 0 && r.height > 0 ? 1 : 0;
      }),
      (n) => n === 1,
      10_000,
    );
    await expectCount(page, SEL.settingsTabGeneral, 1);
    await expectCount(page, SEL.settingsTabBackend, 1);
    await expectCount(page, SEL.settingsTabOutput, 1);
    await expectCount(page, SEL.settingsTabAdvanced, 1);
    await page.keyboard.press('Escape');
    await page.wait(400);
  });

  it('StatusBar shows backend status', async () => {
    await expectVisible(page, SEL.statusBar, 15_000);
    await expectVisible(page, SEL.backendStatus);
    await expectText(page, SEL.backendStatus, 'Backend Ready');
    await expectVisible(page, SEL.statusMode);
    await expectVisible(page, SEL.fileCount);
  });
});
