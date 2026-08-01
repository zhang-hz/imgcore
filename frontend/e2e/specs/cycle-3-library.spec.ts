// frontend/e2e/specs/cycle-3-library.spec.ts — Cycle 3: Library Complete（迁移至 vitest + WebDriver）
import { describe, it, expect } from 'vitest';
import { page, expectVisible, expectCount, expectText } from '../helpers/session';
import { importFiles, clearLibrary } from '../actions';
import { jsClick } from '../helpers/ui';
import { SEL } from '../selectors';

describe('Cycle 3: Library Complete', () => {
  it('T1: Library layout with sort and filter controls', async () => {
    await jsClick(page, SEL.switchLibrary);
    await expectVisible(page, SEL.libraryView);
    await expectVisible(page, SEL.sortBar);
    await expectVisible(page, SEL.filterSearch);
    await expectVisible(page, SEL.filmstripPanel);
  });

  it('T2: Group chips visible', async () => {
    await jsClick(page, SEL.switchLibrary);
    await expectVisible(page, SEL.groupChips);
    await expectVisible(page, SEL.groupAdd);
  });

  it('T3: Multi-select across Library', async () => {
    await clearLibrary(page);
    await importFiles(page, ['gradient-1920x1080.jpg', 'gradient-1920x1080.png']);
    await jsClick(page, SEL.switchLibrary);
    await page.evaluate(() => {
      const els = document.querySelectorAll("[data-testid=\"image-card\"]");
      els[0]?.dispatchEvent(new MouseEvent('click', { bubbles: true, cancelable: true, view: window }));
    });
    await page.wait(800);
    await page.evaluate(() => {
      const els = document.querySelectorAll("[data-testid=\"image-card\"]");
      els[1]?.dispatchEvent(new MouseEvent('click', { bubbles: true, cancelable: true, view: window, ctrlKey: true }));
    });
    await page.wait(800);
    await expectVisible(page, SEL.multiSelectBar);
    await expectText(page, SEL.selectionCount, '2 selected');
  });

  it('T4: Info panel visible', async () => {
    await jsClick(page, SEL.switchLibrary);
    await expectVisible(page, SEL.infoPanel);
  });
});
