// frontend/e2e/sequences/composer.ts — 序列编排：runSequence / when / repeat / runRandomSequence
import type { E2EPage as Page } from '../webdriver/adapter';
import type { TerminateReason } from '../watchdog/Watchdog';
import { importFiles, selectFile } from '../actions/files';
import { addNode, executePipeline, wireExecutablePipeline } from '../actions/pipeline';
import { FIXTURE_NAMES } from './presets';

export interface Step { name: string; run: (page: Page) => Promise<void>; timeoutMs?: number; }

export class SequenceError extends Error {
  constructor(public ctx: { stepIndex: number; stepName: string; cause: Error;
    logTail: unknown[]; alerts: TerminateReason[] }) {
    super(`Sequence failed at step ${ctx.stepIndex} (${ctx.stepName}): ${ctx.cause.message}`);
  }
}

export function mulberry32(seed: number): () => number {
  let a = seed >>> 0;
  return () => {
    a |= 0; a = (a + 0x6D2B79F5) | 0;
    let t = Math.imul(a ^ (a >>> 15), 1 | a);
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

export async function runSequence(page: Page, steps: Step[], opts?: { label?: string }): Promise<void> {
  const watchdog = (page as any).__watchdog as any; // fixture 注入（T7b 接线）
  for (let i = 0; i < steps.length; i++) {
    const s = steps[i];
    watchdog?.startStep?.(s.name, s.timeoutMs ?? 15_000);
    try {
      await s.run(page);
    } catch (cause) {
      // 页面死亡（框架必须捕获的场景）时 evaluate 可能抛错 → 回退空数组
      const logTail = await page
        .evaluate(() => ((window as any).__E2E_LOG_STREAM ?? []).slice(-20))
        .catch(() => [] as unknown[]);
      throw new SequenceError({ stepIndex: i, stepName: s.name, cause: cause as Error,
        logTail, alerts: watchdog?.getDegradationAlerts?.() ?? [] });
    } finally {
      watchdog?.endStep?.(s.name);
    }
  }
  void opts; // label 保留给未来报告/日志（当前仅传参语义）
}

export function when(pred: (page: Page) => Promise<boolean>, thenSteps: Step[], elseSteps: Step[] = []): Step {
  return { name: 'when', run: async (page) => {
    const ok = await pred(page);
    await runSequence(page, ok ? thenSteps : elseSteps);
  }};
}

export function repeat(steps: Step[], times: number): Step {
  return { name: `repeat×${times}`, run: async (page) => {
    for (let i = 0; i < times; i++) await runSequence(page, steps);
  }};
}

const fixtureNames = FIXTURE_NAMES;

export async function runRandomSequence(page: Page, opts: {
  seed: number; rounds: number; opPool: string[]; fileIndices: number[];
  pipelineSteps?: Step[]; batchSteps?: Step[];
  /** 每轮导入后选中第一张图（pipeline_execute 需要 active_file——后端 no_active_file
   *  错误路径来源；默认 false 保持既有行为，11-sequence 依赖此选项） */
  selectFirst?: boolean;
}): Promise<void> {
  const rng = mulberry32(opts.seed);
  for (let r = 0; r < opts.rounds; r++) {
    const opCount = 2 + Math.floor(rng() * 2);            // 2-3 个算子
    const ops = [...opts.opPool].sort(() => rng() - 0.5).slice(0, opCount);
    const fileCount = 2 + Math.floor(rng() * 2);          // 2-3 张
    const files = [...opts.fileIndices].sort(() => rng() - 0.5).slice(0, fileCount);
    // 组装步骤：导入(files) → [选中首图] → 逐算子 addNode → execute → pipelineSteps 回调 → batchSteps 回调
    await runSequence(page, [
      { name: `round${r}-import`, run: (p: Page) => importFiles(p, files.map((i) => fixtureNames[i])) },
      ...(opts.selectFirst
        ? [{ name: `round${r}-select-first`, run: (p: Page) => selectFile(p, 0) }]
        : []),
      ...ops.map((op): Step => ({ name: `round${r}-add-${op}`, run: (p: Page) => addNode(p, op) })),
      // 审计 F25：后端执行要求图中含输入节点（image.input→算子 链），
      // 每轮装配可执行管线后再 execute
      { name: `round${r}-wire-input`, run: (p: Page) => wireExecutablePipeline(p, ops.length) },
      { name: `round${r}-execute`, run: (p: Page) => executePipeline(p) },
      ...(opts.pipelineSteps ?? []),
      ...(opts.batchSteps ?? []),
    ], { label: `random-sequence-round-${r}` });
  }
}
