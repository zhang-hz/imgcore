// frontend/e2e/specs/07-results.spec.ts — C1-C6 + B3: 结果验证（迁移至 vitest + WebDriver）
// 迁移说明（真实行为）：
//  - pipeline_execute 为后端 mock（100ms 后 ok，image_url None，见 report）→
//    预览图像不会真实渲染；可断言的真实面：参数持久化（pipeline_set_params IPC）、
//    before/after 分栏切换、批处理输出文件落盘
//  - before-after-toggle / zoom-* 为本次新增 testid（PreviewView 工具栏真实按钮）
import { describe, it, expect } from 'vitest';
import { page, expectVisible, expectCount, expectText, expectPoll } from '../helpers/session';
import { expectFileExists } from '../actions/asserts';
import { importFiles, selectFile, clearLibrary, addNode, selectNode, setParam, paramValue } from '../actions';
import { sendToBatch, waitForBatchDone } from '../actions/batch';
import { jsClick } from '../helpers/ui';
import { E2E_RUN_DIR } from '../helpers/env';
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
    await selectNode(page, 0);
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
    await importFiles(page, ['gradient-1920x1080.jpg']);
    await addNode(page, 'exposure');
    await jsClick(page, SEL.switchLibrary);
    await sendToBatch(page, 1);
    await waitForBatchDone(page, 1);
    // 输出文件：后端 cwd 相对路径（实测落在 frontend/ 目录，见 report 关注点）
    // 兜底：.e2e-run 与 frontend 两处查找
    // 输出文件：后端 cwd 相对（实测落 frontend/；.e2e-run 与 e2e/ 兜底）
    const candidates = [
      resolve(E2E_RUN_DIR, 'gradient-1920x1080.jpg'),
      resolve(E2E_RUN_DIR, '..', '..', 'gradient-1920x1080.jpg'),
      resolve(E2E_RUN_DIR, '..', 'gradient-1920x1080.jpg'),
    ];
    const found = candidates.find((p) => existsSync(p));
    expect(found, `输出文件未找到（检查 ${candidates.join(', ')}）`).toBeTruthy();
    expectFileExists(found!);
    expect(statSync(found!).size).toBeGreaterThan(0);
  });
});
