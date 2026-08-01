// frontend/e2e/specs/01-app.spec.ts — A1: 应用生命周期与模式切换（迁移至 vitest + WebDriver）
import { describe, it, expect } from 'vitest';
import { page, expectVisible, expectCount, expectText } from '../helpers/session';
import { jsClick } from '../helpers/ui';
import { SEL } from '../selectors';

describe('A1: App lifecycle and mode switching', () => {
  it('app launches and shows develop empty state', async () => {
    await expectVisible(page, SEL.titlebar, 15_000);
    await expectVisible(page, SEL.statusBar);
    await expectText(page, SEL.statusMode, 'Develop');
    // 初始为 Develop 模式：胶片条空态 + 预览空态
    await expectVisible(page, SEL.filmstripListEmpty);
    await expectVisible(page, SEL.previewEmpty);
    await expectText(page, SEL.fileCount, '0 images');
  });

  it('mode switching between Library, Develop and Batch', async () => {
    await expectVisible(page, SEL.titlebar, 15_000);
    await jsClick(page, SEL.switchLibrary);
    await expectVisible(page, SEL.libraryView);
    await expectText(page, SEL.statusMode, 'Library');

    await jsClick(page, SEL.switchDevelop);
    await expectVisible(page, SEL.developView);
    await expectText(page, SEL.statusMode, 'Develop');

    await jsClick(page, SEL.switchBatch);
    await expectVisible(page, SEL.batchView);
    await expectText(page, SEL.statusMode, 'Batch');
  });

  it('title bar shows app name and settings button', async () => {
    await expectVisible(page, SEL.titlebar, 15_000);
    await expectText(page, SEL.appTitle, 'PhotoPipeline');
    await expectVisible(page, SEL.settingsButton);
    await expectVisible(page, SEL.modeSwitch);
  });

  it('status bar displays backend status and file count', async () => {
    await expectVisible(page, SEL.statusBar, 15_000);
    await expectVisible(page, SEL.backendStatus);
    await expectText(page, SEL.fileCount, '0 images');
  });
});
