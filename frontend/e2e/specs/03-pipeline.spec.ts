// frontend/e2e/specs/03-pipeline.spec.ts — A5: 管道编辑器 DAG（迁移至 vitest + WebDriver）
// 迁移说明：
//  - plugin-browser 在 Develop 视图常驻（无 open-plugin-browser 按钮）
//  - 拖拽 = DataTransfer drop 模拟（React Flow onDrop 真实处理器 → pipeline_add_node IPC）
//  - 连线 = store.connectNodes（真实 pipeline_connect_nodes IPC，后端 DAG 循环检测）
//  - undo/redo 为真实行为（B5 修复后 pushUndo 由各 mutating action 在变更前
//    入栈）：undo 恢复变更前快照（store 重放 + setGraph 同步后端），redo 重放
import { describe, it, expect } from 'vitest';
import { page, expectVisible, expectCount, expectText, expectPoll } from '../helpers/session';
import { importFiles, addNode, selectNode, deleteNode } from '../actions';
import { jsClick } from '../helpers/ui';
import { SEL } from '../selectors';

describe('A5: Pipeline Editor DAG', () => {
  it('drop plugin on DAG canvas creates node', async () => {
    await importFiles(page, ['gradient-1920x1080.jpg']);
    // addNode 内部 ensureDevelop 会切到 Develop 视图
    const before = await page.locator(SEL.dagNode).count();
    await addNode(page, 'exposure');
    await expectCount(page, SEL.dagNode, before + 1);
  });

  it('select node shows parameter panel', async () => {
    const before = await page.locator(SEL.dagNode).count();
    await addNode(page, 'exposure');
    await expectCount(page, SEL.dagNode, before + 1);
    await selectNode(page, 0);
    await expectVisible(page, SEL.pluginHeader);
    await expectText(page, SEL.pluginHeader, 'image.exposure');
    await expectPoll(
      () => page.locator(SEL.paramRow).count(),
      (n) => n >= 1,
      10_000,
    );
  });

  it('delete node removes it from canvas', async () => {
    const before = await page.locator(SEL.dagNode).count();
    await addNode(page, 'exposure');
    await expectCount(page, SEL.dagNode, before + 1);
    await deleteNode(page, 0);
    await expectCount(page, SEL.dagNode, before);
  });

  it('connect two nodes creates edge (backend DAG)', async () => {
    const before = await page.locator(SEL.dagNode).count();
    await addNode(page, 'exposure');
    await addNode(page, 'tone-curve');
    await expectCount(page, SEL.dagNode, before + 2);
    // 经 store 连线（React Flow onConnect 同一入口 → pipeline_connect_nodes IPC）
    const edgeCount = await page.evaluate(async () => {
      const w = window as unknown as {
        __stores?: {
          usePipelineStore?: {
            getState: () => {
              nodes: Array<{ id: string }>;
              connectNodes: (s: string, sp: string, t: string, tp: string) => Promise<void>;
            };
          };
        };
      };
      const s = w.__stores?.usePipelineStore?.getState();
      if (!s) return -1;
      // 审计 F25：连接本测试最后添加的两个节点（前序 spec 残留节点
      // 不得参与本测试的连线断言）
      const nodes = s.nodes;
      const a = nodes[nodes.length - 2];
      const b = nodes[nodes.length - 1];
      await s.connectNodes(a.id, 'output', b.id, 'input');
      return (await w.__stores!.usePipelineStore!.getState().nodes.length);
    });
    expect(edgeCount).toBe(before + 2);
    // React Flow 渲染边（真实 DOM：.react-flow__edge）
    const flowEdges = await expectPoll(
      () => page.evaluate(() => document.querySelectorAll(".react-flow__edge").length),
      (n) => n >= 1,
      5_000,
    );
    expect(flowEdges).toBeGreaterThanOrEqual(1);
  });

  it('undo removes node, redo restores it (B5 pushUndo wired)', async () => {
    const before = await page.locator(SEL.dagNode).count();
    await addNode(page, 'exposure');
    await expectCount(page, SEL.dagNode, before + 1);
    await expectVisible(page, SEL.undoButton);
    await expectVisible(page, SEL.redoButton);
    // undo：恢复 addNode 前快照（pushUndo 由 mutating action 入栈，B5 修复）
    await jsClick(page, SEL.undoButton);
    await expectCount(page, SEL.dagNode, before);
    // redo：重放被撤销的变更
    await jsClick(page, SEL.redoButton);
    await expectCount(page, SEL.dagNode, before + 1);
  });
});
