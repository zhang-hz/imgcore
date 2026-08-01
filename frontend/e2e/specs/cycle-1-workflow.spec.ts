// frontend/e2e/specs/cycle-1-workflow.spec.ts — Cycle 1: 最小垂直切片（迁移至 vitest + WebDriver）
import { describe, it, expect } from 'vitest';
import { page, expectVisible, expectCount, expectText, expectPoll } from '../helpers/session';
import { importFiles, clearLibrary, selectFile, addNode, selectNode, setParam, paramValue } from '../actions';
import { sendToBatch, waitForBatchDone } from '../actions/batch';
import { jsClick } from '../helpers/ui';
import { existsSync } from 'fs';
import { resolve } from 'path';
import { E2E_RUN_DIR } from '../helpers/env';
import { SEL } from '../selectors';

describe('Cycle 1: 最小垂直切片', () => {
  it('T1: 点击图片自动切换到 Develop 模式', async () => {
    await clearLibrary(page);
    await importFiles(page, ['gradient-1920x1080.jpg']);
    await jsClick(page, SEL.switchLibrary);
    await expectCount(page, SEL.imageCard, 1);
    await selectFile(page, 0);
    // selectFile 真实行为：自动切 Develop
    await expectText(page, SEL.statusMode, 'Develop');
    await expectVisible(page, SEL.developView);
  });

  it('T2: 从 PluginBrowser 添加 Exposure 节点到 DAG', async () => {
    await expectVisible(page, SEL.pluginBrowser, 10_000);
    await expectCount(page, SEL.pluginCard, 10);
    await addNode(page, 'exposure');
    await expectCount(page, SEL.dagNode, 1);
  });

  it('T3: Exposure 参数设置与持久化', async () => {
    await expectCount(page, SEL.dagNode, 1);
    await selectNode(page, 0);
    await expectVisible(page, SEL.parameterPanel);
    await expectCount(page, SEL.paramRow, 1);
    await setParam(page, 'ev', 1.2);
    const v = await paramValue(page, 'ev');
    expect(Number(v)).toBeCloseTo(1.2, 2);
  });

  it('T4: 发送到 Batch 并导出', async () => {
    await clearLibrary(page);
    await importFiles(page, ['gradient-1920x1080.jpg']);
    // 需 active pipeline：加节点（后端派生 preset 的前提）
    await addNode(page, 'exposure');
    await jsClick(page, SEL.switchLibrary);
    await sendToBatch(page, 1);
    await expectVisible(page, SEL.batchView);
    await waitForBatchDone(page, 1);
    // 输出文件落盘（后端 cwd 相对；实测 frontend/，.e2e-run 兜底）
    const candidates = [
      resolve(E2E_RUN_DIR, 'gradient-1920x1080.jpg'),
      resolve(E2E_RUN_DIR, '..', '..', 'gradient-1920x1080.jpg'),
      resolve(E2E_RUN_DIR, '..', 'gradient-1920x1080.jpg'),
    ];
    expect(candidates.some((p) => existsSync(p)), `输出文件未找到`).toBe(true);
  });
});
