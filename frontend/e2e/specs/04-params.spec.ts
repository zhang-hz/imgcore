// frontend/e2e/specs/04-params.spec.ts — A6+B1: 参数面板（迁移至 vitest + WebDriver）
// 迁移说明：真实 DOM 无 param-slider-* 等 per-param testid；参数行以文本定位
// （ParamRow 渲染 schema key/label）。后端 widget 名大小写与前端契约不符
// （"Slider" vs "slider"，产品 bug，见 report）→ 当前参数控件渲染为文本输入，
// 值链路（onChange → setNodeParams → pipeline_set_params IPC）不受影响。
import { describe, it, expect } from 'vitest';
import { page, expectVisible, expectCount, expectPoll } from '../helpers/session';
import { addNode, selectNode, setParam, paramValue } from '../actions';
import { SEL } from '../selectors';

describe('A6+B1: Parameter panel', () => {
  it('adjust param and verify value persists', async () => {
    await addNode(page, 'exposure');
    await selectNode(page, 0);
    await expectCount(page, SEL.paramRow, 1);
    await setParam(page, 'ev', 1.5);
    const v = await paramValue(page, 'ev');
    expect(Number(v)).toBeCloseTo(1.5, 2);

    // audit 2026-08-03 high#3/4/5 回归：参数修改 → preview_request 触发，
    // 且不携带 pipelineId（后端走 active_pipeline）。可观测面：triggerPreview
    // 本地置 pipelineState='computing'。轮询等待防抖 flush 完成，避免
    // 一次性快照在 flush 前读到 'idle' 的竞态。
    const ps = await expectPoll(
      () =>
        page.evaluate(() => {
          const s = (window as any).__stores?.usePipelineStore?.getState();
          return { pipelineState: s?.pipelineState, pipelineId: s?.pipelineId };
        }),
      (p) => p.pipelineState === 'computing',
      10_000,
    );
    expect(ps.pipelineId).toBeNull();
    expect(ps.pipelineState).toBe('computing');
  });

  it('boolean param flip_h toggles via value input', async () => {
    await addNode(page, 'crop');
    await selectNode(page, 0);
    await expectPoll(
      () => page.locator(SEL.paramRow).count(),
      (n) => n >= 3,
      10_000,
    );
    // flip_h 为布尔参数（当前控件为文本输入，写入 'true'）
    await setParam(page, 'flip_h', 'true');
    const v = await paramValue(page, 'flip_h');
    expect(v).toBe('true');
  });

  it('no node selected shows empty state', async () => {
    // 前一测试的节点选中态残留 → 经 store 取消选择（真实 store action）
    await page.evaluate(() => {
      const w = window as unknown as {
        __stores?: { usePipelineStore?: { getState: () => { selectNode: (id: string | null) => void } } };
      };
      w.__stores?.usePipelineStore?.getState().selectNode(null);
    });
    await page.wait(500);
    await expectVisible(page, SEL.paramsEmpty, 10_000);
  });
});
