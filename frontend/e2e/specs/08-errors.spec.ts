// frontend/e2e/specs/08-errors.spec.ts — C6+D1+D2: 错误处理与恢复（迁移至 vitest + WebDriver）
// 迁移说明（真实 DOM/行为）：
//  - 无 error-toast（真实 toast-item）/ schema-error / retry-button / pipeline-error
//  - 错误面 = ApiClient 失败 → toast-item + __E2E_LOG_STREAM 的 invoke_error 条目
//  - 循环检测：pipeline_connect_nodes 后端 DAG 拒绝循环（DagError::Cycle）→ 经
//    ApiClient 失败 → toast + invoke_error（真实错误面）
//  - 恢复验证：错误后应用不崩溃，后续操作正常（真实行为）
//  - 大库场景：以 4 个真实 fixture 替代 100 张模拟文件（生产包无 DEV 注入）
import { describe, it, expect, beforeEach } from 'vitest';
import { page, expectVisible, expectCount, expectPoll, expectErrors } from '../helpers/session';
import { importFiles, clearLibrary, selectFile, addNode, selectNode, setParam, paramValue } from '../actions';
import { jsClick } from '../helpers/ui';
import { writeFileSync } from 'fs';
import { resolve } from 'path';
import { OUTPUT_DIR } from '../helpers/env';
import { SEL } from '../selectors';

describe('C6+D1+D2: Error handling, recovery, and edge cases', () => {
  // 本 spec 预期产生 error 级日志/错误 toast —— 声明豁免全局 AND 断言
  // （标志由 fixture beforeEach 重置、afterEach 消费后清除）
  beforeEach(() => { expectErrors(); });

  it('unsupported file format: per-file thumbnail failure marked, batch unaffected (F14 contract)', async () => {
    // 审计 F25：P1-A 按审计 F14 实现缩略图逐文件错误隔离——单文件解码失败不再
    // 整批失败（files_thumbnails 返回 {file_id, path: null, error}，无整批
    // invoke_error / "Command failed: files_thumbnails" toast）。按新契约断言：
    // 失败条目保持无缩略图（image-card 无 img），正常文件缩略图照常渲染。
    await clearLibrary(page);
    const bogusPath = resolve(OUTPUT_DIR, 'unsupported.psd');
    writeFileSync(bogusPath, Buffer.from('8BPS\x00\x01fake-psd-content'));
    const start = await page.evaluate(() =>
      (window as unknown as { __E2E_LOG_STREAM?: unknown[] }).__E2E_LOG_STREAM?.length ?? 0);
    // 导入伪 PSD + 正常 fixture（files_add 只校验存在性，伪 PSD 入库成功）
    await page.evaluate(async (p: string) => {
      const w = window as unknown as {
        __TAURI_INTERNALS__?: { invoke: (cmd: string, args: unknown) => Promise<unknown> };
        __stores?: { useAppStore?: { getState: () => { loadFiles: () => Promise<void> } } };
      };
      await w.__TAURI_INTERNALS__!.invoke('files_add', { paths: [p] });
      await w.__stores?.useAppStore?.getState().loadFiles();
    }, bogusPath);
    await importFiles(page, ['gradient-1920x1080.jpg']);
    // 两张卡片都入库（失败文件仍保留在图库，仅缩略图缺失）
    await expectPoll(
      () => page.locator(SEL.imageCard).count(),
      (n) => n >= 2,
      10_000,
    );
    // 逐文件隔离：正常文件缩略图渲染（卡片内出现 img），失败文件保持占位（无 img）
    const okImgCount = await expectPoll(
      () => page.evaluate(() =>
        document.querySelectorAll('[data-testid="image-card"] img').length),
      (n) => n >= 1,
      15_000,
    );
    expect(okImgCount).toBeGreaterThanOrEqual(1);
    // 无整批失败：窗口内不得出现 files_thumbnails 的 invoke_error
    await page.wait(1500);
    const win = await page.evaluate((from: number) =>
      (window as unknown as { __E2E_LOG_STREAM?: Array<{ code?: string; message?: string }> })
        .__E2E_LOG_STREAM?.slice(from) ?? [], start);
    expect(win.some((e) => e.code === 'invoke_error' && (e.message ?? '').includes('files_thumbnails'))).toBe(false);
    // 无整批错误 toast（旧契约的 Command failed: files_thumbnails 不应出现）
    const toasts = await page.evaluate(() =>
      Array.from(document.querySelectorAll('[data-testid="toast-item"]'))
        .map((el) => el.textContent ?? ''));
    expect(toasts.some((t) => t.includes('files_thumbnails'))).toBe(false);
  });

  it('pipeline cyclic connection is rejected at connect time (backend cycle check)', async () => {
    // 产品 bug B4 修复后（pipeline_connect_nodes 落边前 Kahn 环检测）：
    // a→b、b→c 成功；c→a 成环被后端拒绝（cycle_detected）→ ApiClient 失败
    // 审计 F25：测试前清空 DAG（前端 clearPipeline + 后端 pipeline_set_graph
    // 空图）——跨 spec 共享单应用实例，前序测试残留节点会污染 s.nodes 前三项
    // 与 react-flow__edge 计数；invoke_error 断言加 from 窗口（对比测试起点）。
    await page.evaluate(async () => {
      const w = window as unknown as {
        __TAURI_INTERNALS__?: { invoke: (cmd: string, args: unknown) => Promise<unknown> };
        __stores?: { usePipelineStore?: { getState: () => { clearPipeline: () => void } } };
      };
      w.__stores?.usePipelineStore?.getState().clearPipeline();
      await w.__TAURI_INTERNALS__?.invoke('pipeline_set_graph', {
        graph: { format_version: 1, nodes: [], edges: [], metadata: { name: '', created_at: Date.now(), modified_at: Date.now(), version: 1 } },
      });
      return 'OK';
    });
    await page.wait(800);
    const streamStart = await page.evaluate(() =>
      (window as unknown as { __E2E_LOG_STREAM?: unknown[] }).__E2E_LOG_STREAM?.length ?? 0);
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
    // 拒绝经 ApiClient 失败链路 → 本测试窗口内出现 invoke_error
    // （审计 F25：from 窗口对比测试起点，避免被前序 spec 的历史条目满足）
    const win = await expectPoll(
      () => page.evaluate((f: number) => {
        const s = (window as unknown as { __E2E_LOG_STREAM?: Array<{ code?: string }> }).__E2E_LOG_STREAM ?? [];
        return s.slice(f).some((e) => e.code === 'invoke_error');
      }, streamStart),
      (v: boolean) => v === true,
      10_000,
    );
    expect(win).toBe(true);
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
