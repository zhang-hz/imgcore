// frontend/e2e/specs/07-results.spec.ts — C1-C6 + B3: 结果验证（迁移至 vitest + WebDriver）
// 迁移说明（真实行为）：
//  - pipeline_execute 为后端 mock（100ms 后 ok，image_url None，见 report）→
//    预览图像不会真实渲染；可断言的真实面：参数持久化（pipeline_set_params IPC）、
//    before/after 分栏切换、批处理输出文件落盘
//  - before-after-toggle / zoom-* 为本次新增 testid（PreviewView 工具栏真实按钮）
import { describe, it, expect } from 'vitest';
import { page, expectVisible, expectCount, expectText, expectPoll } from '../helpers/session';
import { expectFileExists } from '../actions/asserts';
import { importFiles, selectFile, clearLibrary, addNode, selectNode, setParam, paramValue, wireExecutablePipeline, clearPipelineGraph } from '../actions';
import { sendToBatch, waitForBatchDone } from '../actions/batch';
import { jsClick } from '../helpers/ui';
import { E2E_RUN_DIR, OUTPUT_DIR } from '../helpers/env';
import { resolve } from 'path';
import { existsSync, statSync } from 'fs';
import { SEL } from '../selectors';

describe('C1-C6 + B3: Result verification', () => {
  it('before/after toggle switches preview split view', async () => {
    await clearLibrary(page);
    await importFiles(page, ['gradient-1920x1080.jpg']);
    await selectFile(page, 0);
    await expectVisible(page, SEL.previewCanvas);
    await jsClick(page, SEL.beforeAfterToggle);
    await expectPoll(
      () => page.locator(SEL.previewCanvas).text(),
      (t) => t.includes('Before') && t.includes('After'),
      5_000,
    );
    await jsClick(page, SEL.beforeAfterToggle);
    await expectPoll(
      () => page.locator(SEL.previewCanvas).text(),
      (t) => !t.includes('Before'),
      5_000,
    );
  });

  it('crop operator width/height params persist', async () => {
    await importFiles(page, ['gradient-1920x1080.jpg']);
    await selectFile(page, 0);
    await addNode(page, 'crop');
    await wireExecutablePipeline(page, 1); // 审计 F25：参数变更触发预览渲染，需 input 节点
    await selectNode(page, 1); // 选中 crop（input 节点最后添加，倒数第二）
    await expectPoll(
      () => page.locator(SEL.paramRow).count(),
      (n) => n >= 3,
      10_000,
    );
    await setParam(page, 'width', 400);
    await setParam(page, 'height', 300);
    const w = await paramValue(page, 'width');
    const h = await paramValue(page, 'height');
    expect(Number(w)).toBe(400);
    expect(Number(h)).toBe(300);
  });

  it('batch export creates valid output files', async () => {
    await clearLibrary(page);
    await clearPipelineGraph(page); // 审计 F25：清空 DAG（残留节点致 evaluate_error）
    await importFiles(page, ['gradient-1920x1080.jpg']);
    await addNode(page, 'exposure');
    await wireExecutablePipeline(page, 1); // 审计 F25：可执行管线需 input 节点
    await jsClick(page, SEL.switchLibrary);
    // 审计 F25：时间戳归因——旧断言仅检查文件存在，可被上一轮/前序 spec 的
    // 残留输出文件满足（假绿）。记录批次提交前的 mtime 基准，断言输出文件
    // 在本批次之后被重新写入（真实导出证据）。
    const mtimeFloor = Date.now() - 5_000;
    await sendToBatch(page, 1);
    await waitForBatchDone(page, 1);
    // 输出文件：审计 F25 后批处理显式输出到 OUTPUT_DIR（.e2e-run/output）；
    // 保留旧候选兜底（前序版本 cwd 落盘）
    const candidates = [
      resolve(OUTPUT_DIR, 'gradient-1920x1080.jpg'),
      resolve(E2E_RUN_DIR, 'gradient-1920x1080.jpg'),
      resolve(E2E_RUN_DIR, '..', '..', 'gradient-1920x1080.jpg'),
      resolve(E2E_RUN_DIR, '..', 'gradient-1920x1080.jpg'),
    ];
    const found = candidates.find((p) => existsSync(p));
    expect(found, `输出文件未找到（检查 ${candidates.join(', ')}）`).toBeTruthy();
    expectFileExists(found!);
    expect(statSync(found!).size).toBeGreaterThan(0);
    // 本批次写入证据：mtime 不得早于批次提交前基准（残留文件不满足）
    expect(statSync(found!).mtimeMs, `输出文件 mtime 未更新（残留文件满足断言）`).toBeGreaterThan(mtimeFloor);
  });
});
