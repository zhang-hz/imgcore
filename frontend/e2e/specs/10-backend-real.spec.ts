// frontend/e2e/specs/10-backend-real.spec.ts — 路径指纹全命中（AND）：真实后端行为验收。
// brief（playwright 语法）适配说明（迁移至 vitest + WebDriver 后的真实行为）：
//  - graph_build / params_applied 日志码在真实后端不存在（逐码核对 crates/imgcore-tasks、
//    imgcore-tui）——指纹链以真实发射的证据点为准：
//    decode_done → op_process×N → evaluate_done → encode_done → write_done → preview_rendered
//  - FP1：files_add 为单次批量 IPC（4 路径一次调用 → 1 条 invoke_ok(files_add)），
//    非 brief 假设的每条 1 条——断言 invoke_ok 计数 + store 文件数 + 卡片数
//  - preview_updated 是 app_event（不入日志流）；其 ok 状态的 DOM 观测面 = preview-img 渲染
//  - CP8 cancel：4 图批次在 IPC 往返前即完成（batch_start 同步跑完）；且后端 CancelToken
//    为一次性（BatchScheduler::run 无 reset）——触发即取消后续所有批次（文档化差距），
//    故套件内不实际触发 batch_cancel：断言真实 UI 面（batch-stop disabled）并文档化
//  - CP9 retry：无失败项 → 后端返回 batch_retry_empty（文档化错误契约，invoke_error +
//    toast 真实失败面）；batch_retried 成功码需要失败项——不伪造损坏文件（08-errors 已覆盖）
//  - CP10 reload：套件内单实例应用无法重启——以 presets_list 重查 + 磁盘 state 文件断言持久化
//  - CP11 dialog：files_open_dialog 打开原生 GTK 对话框并阻塞直至用户交互——WebDriver
//    只能驱动 webview，无法操作原生窗口（文档化差距，不点击 toolbar-import 以避免挂起）
import { describe, it, expect } from 'vitest';
import { page, expectPoll, expectVisible, expectErrors } from '../helpers/session';
import { importFiles, clearLibrary, selectFile, addNode, selectNode, setParam } from '../actions';
import { executePipeline } from '../actions/pipeline';
import { sendToBatch, waitForBatchDone } from '../actions/batch';
import { expectLogChain, expectNoLogEntry, expectFileExists, expectFileDiffers } from '../actions/asserts';
import { jsClick } from '../helpers/ui';
import { existsSync, readFileSync } from 'fs';
import { resolve } from 'path';
import { E2E_RUN_DIR, FIXTURES_DIR, OUTPUT_DIR, ROOT } from '../helpers/env';
import { SEL } from '../selectors';

const FIXTURES = [
  'gradient-1920x1080.png',
  'gradient-1920x1080.jpg',
  'gradient-1920x1080.tiff',
  'gradient-1920x1080.webp',
];

interface StreamEntry {
  code?: string;
  level?: string;
  message?: string;
  kind?: string;
  state?: string;
}

async function readStream(): Promise<StreamEntry[]> {
  return page.evaluate(() =>
    (window as unknown as { __E2E_LOG_STREAM?: StreamEntry[] }).__E2E_LOG_STREAM ?? []);
}

/** 等待日志链在增量窗口 [from, …) 内出现（execute 为后台渲染，条目异步到达） */
async function expectLogChainEventually(
  steps: { code: string; level?: string }[],
  from: number,
  timeoutMs = 20_000,
): Promise<void> {
  await expectPoll(
    async () => { await expectLogChain(page, steps, from); return true; },
    (ok) => ok === true,
    timeoutMs,
  );
}

describe('10: 后端真实化路径指纹全命中（AND）', () => {
  it('FP1: 导入 4 个真实 fixture → 4 文件入库 + files_list 刷新', async () => {
    await clearLibrary(page);
    const before = (await readStream()).length;
    await importFiles(page, FIXTURES);
    // 文档化：importFiles 经 __TAURI_INTERNALS__ 直调 files_add（测试钩子路径）——
    // 绕过前端 ApiClient，故无 invoke_ok(files_add)（计划假设的 4 条在真实链路不成立）；
    // 后端 files_add 亦无日志码。真实可观测证据 = 导入后 loadFiles 刷新（invoke_ok(files_list)）
    // + store 文件数 + 卡片数
    await expectPoll(
      async () => (await readStream()).slice(before)
        .some((e) => e.code === 'invoke_ok' && e.message === 'files_list'),
      (v) => v === true,
      10_000,
    );
    const fileCount = await page.evaluate(() =>
      (window as unknown as {
        __stores?: { useAppStore?: { getState: () => { files: unknown[] } } };
      }).__stores?.useAppStore?.getState().files.length ?? 0);
    expect(fileCount).toBeGreaterThanOrEqual(4);
    await expectPoll(() => page.locator(SEL.imageCard).count(), (n) => n >= 4, 10_000);
  });

  it('FP2: exposure+contrast 节点 + 连线 + 参数 → 真实 IPC 证据', async () => {
    await selectFile(page, 0); // 真实行为：自动切 Develop + 后端记录 active_file
    const before = (await readStream()).length;
    const beforeNodes = await page.locator(SEL.dagNode).count();
    await addNode(page, 'image.exposure');
    await addNode(page, 'image.contrast');
    await expectPoll(() => page.locator(SEL.dagNode).count(), (n) => n >= beforeNodes + 2, 10_000);
    // 连线：store.connectNodes（与 React Flow onConnect 同一入口 → pipeline_connect_nodes IPC）
    await page.evaluate(async () => {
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
      if (!s) throw new Error('usePipelineStore 不可用');
      const nodes = s.nodes;
      const a = nodes[nodes.length - 2];
      const b = nodes[nodes.length - 1];
      await s.connectNodes(a.id, 'output', b.id, 'input');
    });
    // 参数：选中倒数第二个节点（本测试的 exposure）→ setParam（真实键盘链路）
    await selectNode(page, 1);
    await setParam(page, 'ev', 1.0);
    // FP2 证据：pipeline_add_node ×2 + connect_nodes + set_params（invoke_ok 流）
    await expectPoll(
      async () => (await readStream()).slice(before)
        .filter((e) => e.code === 'invoke_ok' && e.message === 'pipeline_add_node').length,
      (n) => n >= 2,
      10_000,
    );
    await expectPoll(
      async () => (await readStream()).slice(before)
        .some((e) => e.code === 'invoke_ok' && e.message === 'pipeline_connect_nodes'),
      (v) => v === true,
      10_000,
    );
    await expectPoll(
      async () => (await readStream()).slice(before)
        .some((e) => e.code === 'invoke_ok' && e.message === 'pipeline_set_params'),
      (v) => v === true,
      10_000,
    );
    // 边渲染（真实 DOM）
    await expectPoll(
      () => page.evaluate(() => document.querySelectorAll(".react-flow__edge").length),
      (n) => n >= 1,
      10_000,
    );
  });

  it('FP3+CP1-6+FP4: pipeline_execute → 指纹链全命中 + 预览图真实渲染', async () => {
    const before = (await readStream()).length;
    await executePipeline(page);
    // FP3: invoke_ok(pipeline_execute)（执行在后台渲染，条目异步到达 → 轮询）
    await expectPoll(
      async () => (await readStream()).slice(before)
        .some((e) => e.code === 'invoke_ok' && e.message === 'pipeline_execute'),
      (v) => v === true,
      15_000,
    );
    // CP1-6: 指纹链（真实发射点；graph_build/params_applied 不存在——产品差距文档化）
    await expectLogChainEventually([
      { code: 'decode_done', level: 'info' },
      { code: 'op_process', level: 'info' },
      { code: 'op_process', level: 'info' },
      { code: 'evaluate_done', level: 'info' },
      { code: 'encode_done', level: 'info' },
      { code: 'write_done', level: 'info' },
      { code: 'preview_rendered', level: 'info' },
    ], before, 20_000);
    // FP4: preview_updated{ok} 的 DOM 观测面 = preview-img（src 非空 + 图片真实解码）
    await page.locator(SEL.previewImg).waitForVisible(20_000);
    const src = await page.locator(SEL.previewImg).attr('src');
    expect(src).toBeTruthy();
    await expectPoll(
      // evaluate 回调在页面上下文执行：模块引用（SEL）会被 vitest SSR 转换重写为
      // __vite_ssr_import_*（页面内不存在）→ 选择器经参数传入（helpers/ui.ts 同模式）
      () => page.evaluate((sel: string) => {
        const img = document.querySelector(sel) as HTMLImageElement | null;
        return img ? img.naturalWidth : 0;
      }, SEL.previewImg),
      (w) => (w as number) > 0,
      20_000,
    );
  });

  it('FP5+CP7: 批处理 4 图 → batch_started→batch_completed + 每文件指纹 + 输出落盘且异于原图', async () => {
    await clearLibrary(page);
    await importFiles(page, FIXTURES);
    // active pipeline 需非空（batch 从 active_pipeline 派生 preset——spec §9）
    await addNode(page, 'exposure');
    await jsClick(page, SEL.switchLibrary);
    const before = (await readStream()).length;
    await sendToBatch(page, 4);
    await waitForBatchDone(page, 4);
    // CP7: batch_started → batch_completed（同批次窗口内有序）
    await expectLogChainEventually([
      { code: 'batch_started', level: 'info' },
      { code: 'batch_completed', level: 'info' },
    ], before, 15_000);
    // 每文件指纹证据（4 文件并行：decode/op/encode/write 各 ≥4）。
    // 条目经日志桥/进度事件双通道异步投递（main.rs 两个独立 drain 游标——
    // 可能迟到或重复）→ 计数用轮询而非一次性快照；
    // write_done：预览路径（commands/pipeline.rs）与批处理路径
    // （imgcore-tasks BatchTask，F4 修复）均逐文件发射
    await expectPoll(
      async () => {
        const win = (await readStream()).slice(before);
        const count = (code: string) => win.filter((e) => e.code === code).length;
        return {
          decode: count('decode_done'),
          op: count('op_process'),
          encode: count('encode_done'),
          write: count('write_done'),
        };
      },
      (c) => c.decode >= 4 && c.op >= 4 && c.encode >= 4 && c.write >= 4,
      15_000,
    );
    // FP5: 输出文件（后端 cwd 相对——实测 frontend/；.e2e-run / OUTPUT_DIR 兜底）
    const cwdCandidates = [
      resolve(ROOT, 'frontend'),
      resolve(E2E_RUN_DIR, '..', '..'),
      resolve(E2E_RUN_DIR, '..'),
      resolve(E2E_RUN_DIR),
      OUTPUT_DIR,
    ];
    for (const name of FIXTURES) {
      const out = cwdCandidates.find((dir) => existsSync(resolve(dir, name)));
      expect(out, `输出文件缺失: ${name}（候选: ${cwdCandidates.join(',')}）`).toBeDefined();
      expectFileExists(resolve(out!, name));
      expectFileDiffers(resolve(out!, name), resolve(FIXTURES_DIR, name));
    }
  });

  it('CP9: 重试无失败项 → 后端 batch_retry_empty（文档化契约）', async () => {
    expectErrors(); // invoke_error 属 error 级——豁免全局 AND，直接断言流
    // 前一批无失败项：status 已就绪（BatchView 5s 轮询 loadStatus）
    await expectPoll(
      () => page.evaluate(() => {
        const b = (window as unknown as {
          __stores?: { useBatchStore?: { getState: () => { status: { batch_id: string } | null } } };
        }).__stores?.useBatchStore?.getState();
        return b?.status?.batch_id ?? null;
      }),
      (v) => v !== null,
      10_000,
    );
    const before = (await readStream()).length;
    // 与 BatchQueueRow 重试按钮同一 store 入口（retryItems → batch_retry IPC）
    const res = await page.evaluate(async () => {
      const w = window as unknown as {
        __stores?: { useBatchStore?: { getState: () => { retryItems: (ids: string[]) => Promise<void> } } };
      };
      const b = w.__stores?.useBatchStore?.getState();
      if (!b) return 'no-store';
      try {
        await b.retryItems([]);
        return 'no-throw';
      } catch (e) {
        return `threw:${String(e)}`;
      }
    });
    expect(res).toContain('threw');
    // 真实失败面：invoke_error（message 含 batch_retry）+ error toast
    await expectPoll(
      async () => (await readStream()).slice(before)
        .some((e) => e.code === 'invoke_error' && (e.message ?? '').includes('batch_retry')),
      (v) => v === true,
      10_000,
    );
    await expectPoll(
      () => page.evaluate((sel: string) => {
        const t = document.querySelector(sel);
        return t ? (t.textContent ?? '') : '';
      }, SEL.toastItem),
      (t) => t.includes('Command failed') && t.includes('batch_retry'),
      10_000,
    );
    // 文档化：batch_retried 成功码需要失败项（后端 batch_retry 空选集 → batch_retry_empty）；
    // 本套件不伪造损坏文件（08-errors 已覆盖错误导入面，后端单测覆盖重试路径）
  });

  it('CP8: 暂停/恢复日志 + 取消的真实面（文档化差距）', async () => {
    await jsClick(page, SEL.switchBatch);
    const before = (await readStream()).length;
    // 与 BatchProgress 按钮同一 store 入口（pauseBatchV2/resumeBatch → 真实 IPC）
    await page.evaluate(async () => {
      const w = window as unknown as {
        __stores?: {
          useBatchStore?: {
            getState: () => { pauseBatchV2: () => Promise<void>; resumeBatch: () => Promise<void> };
          };
        };
      };
      const b = w.__stores?.useBatchStore?.getState();
      if (!b) throw new Error('useBatchStore 不可用');
      await b.pauseBatchV2();
      await b.resumeBatch();
    });
    // CP8（部分）：batch_paused → batch_resumed 条目（前端 store + 后端 scheduler 均真实发射）
    await expectLogChainEventually([
      { code: 'batch_paused', level: 'info' },
      { code: 'batch_resumed', level: 'info' },
    ], before, 10_000);
    // 取消的真实面：批次完成后 batch-stop 按钮存在且 disabled（DOM 状态）——
    // 文档化：batch_cancel 只在运行窗口内生效；4 图批次在 IPC 往返前即完成（batch_start
    // 同步跑完）；且后端 CancelToken 为一次性（crates/imgcore-tasks/src/batch.rs 的
    // BatchScheduler::run 无 reset）——触发即取消后续所有批次，故套件内不实际触发
    await expectPoll(
      () => page.evaluate((sel: string) => {
        const el = document.querySelector(sel) as HTMLButtonElement | null;
        return el ? el.disabled : null;
      }, SEL.batchStop),
      (v) => v === true,
      10_000,
    );
  });

  it('CP10: preset 保存 → preset_saved 条目 + presets_list 可见 + 磁盘持久化', async () => {
    const before = (await readStream()).length;
    const name = `e2e-preset-${Date.now()}`;
    const listed = await page.evaluate(async (presetName: string) => {
      const w = window as unknown as {
        __TAURI_INTERNALS__?: { invoke: (cmd: string, args: unknown) => Promise<unknown> };
      };
      const t = w.__TAURI_INTERNALS__;
      if (!t) throw new Error('__TAURI_INTERNALS__ 不可用');
      // 真实后端面：取当前 active_pipeline（PersistedGraph）→ presets_save
      // （与前端 presetsApi.save 同一命令；presets_save 无前端 UI 入口——产品差距文档化）
      const graph = await t.invoke('pipeline_get_graph', {});
      const now = Math.floor(Date.now() / 1000);
      await t.invoke('presets_save', {
        preset: {
          id: crypto.randomUUID(),
          name: presetName,
          graph,
          metadata: { created_at: now, updated_at: now, description: '', icon_path: null },
        },
      });
      // "reload" 的进程内等价：重新查询后端持久化状态（presets_list）
      const list = await t.invoke('presets_list', {}) as Array<{ name: string }>;
      return list.map((p) => p.name);
    }, name);
    expect(listed).toContain(name);
    // preset_saved 后端日志（日志桥 → 流）
    await expectPoll(
      async () => (await readStream()).slice(before).some((e) => e.code === 'preset_saved'),
      (v) => v === true,
      10_000,
    );
    // 磁盘持久化（真实落盘；进程重启由套件外集成脚本覆盖——套件内单实例无法重启）
    const stateCandidates = [
      resolve(E2E_RUN_DIR, '..', '..', 'imgcore-state.json'),
      resolve(E2E_RUN_DIR, 'imgcore-state.json'),
    ];
    const statePath = stateCandidates.find((p) => existsSync(p));
    expect(statePath, `imgcore-state.json 未找到（候选: ${stateCandidates.join(',')}）`).toBeDefined();
    const stateJson = readFileSync(statePath!, 'utf-8');
    expect(stateJson).toContain(name);
  });

  it('CP11: 原生文件对话框（文档化差距：WebDriver 无法驱动原生 GTK 对话框）', async () => {
    await jsClick(page, SEL.switchLibrary);
    // toolbar-import 是 files_open_dialog 的真实触发面（FilmstripToolbar → filesApi.openDialog）
    await expectVisible(page, SEL.toolbarImport, 10_000);
    // 文档化：files_open_dialog（crates/imgcore-tui/src/commands/files.rs:333）调用
    // app.dialog().file().blocking_pick_files()——原生 GTK 对话框阻塞至用户交互；
    // dialog_opened 条目仅在用户选中文件后记录。WebDriver 只能驱动 webview，无法操作
    // 原生窗口 → 该路径在自动化环境下不可观测（不点击 toolbar-import 以避免 IPC 挂起）
  });

  it('CP12: 全流无 degraded 日志（AND 全局断言的显式化）', async () => {
    await expectNoLogEntry(page, 'degraded');
  });
});
