// frontend/e2e/specs/cycle-4-batch.spec.ts — Cycle 4: Batch View（迁移至 vitest + WebDriver）
import { describe, it } from 'vitest';
import { page, expectVisible } from '../helpers/session';
import { jsClick } from '../helpers/ui';
import { SEL } from '../selectors';

describe('Cycle 4: Batch View', () => {
  it('T1: Batch layout displays all panels', async () => {
    await jsClick(page, SEL.switchBatch);
    await expectVisible(page, SEL.batchView);
    await expectVisible(page, SEL.batchQueue);
    await expectVisible(page, SEL.batchProgress);
    await expectVisible(page, SEL.batchParams);
    await expectVisible(page, SEL.batchLog);
  });

  it('T2: Apply to All button visible', async () => {
    await jsClick(page, SEL.switchBatch);
    await expectVisible(page, SEL.applyToAll);
  });

  it('T3: Log filter controls visible', async () => {
    await jsClick(page, SEL.switchBatch);
    await expectVisible(page, SEL.batchLog);
    await expectVisible(page, SEL.logLevelFilter);
    await expectVisible(page, SEL.logSourceFilter);
  });
});
