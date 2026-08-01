// frontend/e2e/specs/08-errors.spec.ts — C6+D1+D2: 错误处理与恢复（迁移至 vitest + WebDriver）
// 迁移说明（真实 DOM/行为）：
//  - 无 error-toast（真实 toast-item）/ schema-error / retry-button / pipeline-error
//  - 错误面 = ApiClient 失败 → toast-item + __E2E_LOG_STREAM 的 invoke_error 条目
//  - 循环检测：pipeline_connect_nodes 后端 DAG 拒绝循环（DagError::Cycle）→ 经
//    ApiClient 失败 → toast + invoke_error（真实错误面）
//  - 恢复验证：错误后应用不崩溃，后续操作正常（真实行为）
//  - 大库场景：以 4 个真实 fixture 替代 100 张模拟文件（生产包无 DEV 注入）
import { describe, it, expect, beforeEach } from 'vitest';
import { page, expectVisible, expectCount, expectText, expectPoll, expectErrors } from '../helpers/session';
import { importFiles, clearLibrary, selectFile, addNode, selectNode, setParam, paramValue } from '../actions';
import { expectNoLogEntry } from '../actions/asserts';
import { jsClick } from '../helpers/ui';
import { writeFileSync } from 'fs';
import { resolve } from 'path';
import { OUTPUT_DIR } from '../helpers/env';
import { SEL } from '../selectors';

describe('C6+D1+D2: Error handling, recovery, and edge cases', () => {
  // 本 spec 预期产生 error 级日志/错误 toast —— 声明豁免全局 AND 断言
  // （标志由 fixture beforeEach 重置、afterEach 消费后清除）
  beforeEach(() => { expectErrors(); });

  it('unsupported file format surfaces error toast and stream entry', async () => {
    await clearLibrary(page);
    const bogusPath = resolve(OUTPUT_DIR, 'unsupported.psd');
    writeFileSync(bogusPath, Buffer.from('8BPS\x00\x01fake-psd-content'));
    // 导入伪 PSD → 缩略图解码失败 → ApiClient 失败链路
    await page.evaluate(async (p: string) => {
      const w = window as unknown as {
        __TAURI_INTERNALS__?: { invoke: (cmd: string, args: unknown) => Promise<unknown> };
        __stores?: { useAppStore?: { getState: () => { loadFiles: () => Promise<void> } } };
      };
      await w.__TAURI_INTERNALS__!.invoke('files_add', { paths: [p] });
      await w.__stores?.useAppStore?.getState().loadFiles();
    }, bogusPath);
    // 错误 toast 出现（真实 DOM：toast-item）
    await expectPoll(
      () => page.evaluate(() => {
        const t = document.querySelector("[data-testid=\"toast-item\"]");
        return t ? (t.textContent ?? '') : '';
      }),
      (t) => t.includes('files_thumbnails') || t.includes('Command failed'),
      10_000,
    );
    // 流内出现 invoke_error
    const stream = await expectPoll(
      () => page.evaluate(() => (window as unknown as { __E2E_LOG_STREAM?: Array<{ code?: string; message?: string }> }).__E2E_LOG_STREAM ?? []),
      (s) => (s as Array<{ code?: string }>).some((e) => e.code === 'invoke_error'),
      10_000,
    );
    expect((stream as Array<{ code?: string }>).some((e) => e.code === 'invoke_error')).toBe(true);
  });

  it('pipeline cyclic connection is rejected at connect time (backend cycle check)', async () => {
    // 产品 bug B4 修复后（pipeline_connect_nodes 落边前 Kahn 环检测）：
    // a→b、b→c 成功；c→a 成环被后端拒绝（cycle_detected）→ ApiClient 失败
    await addNode(page, 'exposure');
    await addNode(page, 'tone-curve');
    await addNode(page, 'levels');
    const results = await page.evaluate(async () => {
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
      if (!s) return 'NO_STORE';
      const [a, b, c] = s.nodes;
      const out: string[] = [];
      for (const [src, tgt] of [[a.id, b.id], [b.id, c.id], [c.id, a.id]] as Array<[string, string]>) {
        try {
          await s.connectNodes(src, 'output', tgt, 'input');
          out.push('ok');
        } catch {
          out.push('rejected');
        }
      }
      return out.join(',');
    });
    expect(results).toBe('ok,ok,rejected');
    // 仅两条边渲染（成环的第三条被拒绝，React Flow 真实 DOM）
    await expectPoll(
      () => page.evaluate(() => document.querySelectorAll(".react-flow__edge").length),
      (n) => n === 2,
      10_000,
    );
    // 拒绝经 ApiClient 失败链路 → 流内出现 invoke_error
    const stream = await expectPoll(
      () => page.evaluate(() => (window as unknown as { __E2E_LOG_STREAM?: Array<{ code?: string }> }).__E2E_LOG_STREAM ?? []),
      (s) => (s as Array<{ code?: string }>).some((e) => e.code === 'invoke_error'),
      10_000,
    );
    expect((stream as Array<{ code?: string }>).some((e) => e.code === 'invoke_error')).toBe(true);
  });

  it('app recovers after error: subsequent operations work', async () => {
    // 前序错误（缩略图/循环）后：导入、选图、加节点、参数设置仍正常
    await clearLibrary(page);
    await importFiles(page, ['gradient-1920x1080.jpg']);
    await selectFile(page, 0);
    await addNode(page, 'exposure');
    await selectNode(page, 0);
    await setParam(page, 'ev', 0.8);
    const v = await paramValue(page, 'ev');
    expect(Number(v)).toBeCloseTo(0.8, 2);
    // 界面未崩溃
    await expectVisible(page, SEL.developView);
    await expectVisible(page, SEL.titlebar);
  });

  it('large library renders without freeze', async () => {
    await clearLibrary(page);
    await importFiles(page, [
      'gradient-1920x1080.png',
      'gradient-1920x1080.jpg',
      'gradient-1920x1080.tiff',
      'gradient-1920x1080.webp',
    ]);
    await expectCount(page, SEL.imageCard, 4);
    await expectVisible(page, SEL.filmstripList);
    await jsClick(page, SEL.switchLibrary);
    await expectCount(page, SEL.galleryCard, 4);
  });
});
