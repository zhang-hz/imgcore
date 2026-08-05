// frontend/e2e/specs/cycle-1-workflow.spec.ts — Cycle 1: 最小垂直切片（迁移至 vitest + WebDriver）
import { describe, it, expect } from 'vitest';
import { page, expectVisible, expectCount, expectText, expectPoll } from '../helpers/session';
import { importFiles, clearLibrary, selectFile, addNode, selectNode, setParam, paramValue, wireExecutablePipeline, clearPipelineGraph } from '../actions';
import { sendToBatch, waitForBatchDone } from '../actions/batch';
import { jsClick } from '../helpers/ui';
import { existsSync } from 'fs';
import { resolve } from 'path';
import { E2E_RUN_DIR, OUTPUT_DIR } from '../helpers/env';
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
    // 审计 F25：相对断言——单应用实例跨 spec 共享 DAG（前序 spec 可能已留节点），
    // 精确计数与顺序依赖绑定；记录起点后断言 +1
    const before = await page.locator(SEL.dagNode).count();
    await addNode(page, 'exposure');
    await expectCount(page, SEL.dagNode, before + 1);
  });

  it('T3: Exposure 参数设置与持久化', async () => {
    // 审计 F25：改为相对断言（DAG 非空即可选中节点），不再依赖跨 spec 的精确计数
    await expectPoll(
      () => page.locator(SEL.dagNode).count(),
      (n) => n >= 1,
      10_000,
    );
    await selectNode(page, 0);
    await expectVisible(page, SEL.parameterPanel);
    await expectCount(page, SEL.paramRow, 1);
    await setParam(page, 'ev', 1.2);
    const v = await paramValue(page, 'ev');
    expect(Number(v)).toBeCloseTo(1.2, 2);
  });

  it('T4: 发送到 Batch 并导出', async () => {
    await clearLibrary(page);
    // 审计 F25：清空 DAG（T2/T3 节点无输入链 + 跨 spec 残留 → 批处理 evaluate_error）
    await clearPipelineGraph(page);
    await importFiles(page, ['gradient-1920x1080.jpg']);
    // 需 active pipeline：加节点（后端派生 preset 的前提）。
    // 审计 F25：后端执行要求图中含输入节点（image.input→算子 链）
    await addNode(page, 'exposure');
    await wireExecutablePipeline(page, 1);
    await jsClick(page, SEL.switchLibrary);
    await sendToBatch(page, 1);
    await expectVisible(page, SEL.batchView);
    await waitForBatchDone(page, 1);
    // 输出文件落盘（审计 F25 后显式输出到 OUTPUT_DIR；旧候选兜底）
    const candidates = [
      resolve(OUTPUT_DIR, 'gradient-1920x1080.jpg'),
      resolve(E2E_RUN_DIR, 'gradient-1920x1080.jpg'),
      resolve(E2E_RUN_DIR, '..', '..', 'gradient-1920x1080.jpg'),
      resolve(E2E_RUN_DIR, '..', 'gradient-1920x1080.jpg'),
    ];
    expect(candidates.some((p) => existsSync(p)), `输出文件未找到`).toBe(true);
  });
});
