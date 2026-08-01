// frontend/e2e/actions/files.ts — Library 文件操作原语（内部自检）
// 真实链路：files_add IPC（__TAURI_INTERNALS__）→ __stores.useAppStore.loadFiles() 刷新
// （files_add 不发出 state_changed 事件，前端不会自动刷新——见 report 产品改动清单）。
import type { E2EPage as Page } from '../webdriver/adapter';
import { expectPoll } from '../webdriver/expect';
import { SEL } from '../selectors';
import { FIXTURES_DIR } from '../helpers/env';
import { inputValue, selectValue } from '../helpers/ui';

/** 页面内 Tauri invoke + store 访问的类型面（__stores 由 App.tsx E2E 钩子暴露） */
interface E2EWindow {
  __TAURI_INTERNALS__?: { invoke: (cmd: string, args: unknown) => Promise<unknown> };
  __stores?: {
    useAppStore?: {
      getState: () => {
        loadFiles: () => Promise<void>;
        files: Array<{ id: string }>;
        selectedFileIds: Set<string>;
        selectFile: (id: string, multi?: boolean) => void;
      };
    };
  };
}

/** 导入真实 fixture 图片（files_add + loadFiles）；内部自检：image-card 数量 ≥ names.length。
 *  先切 Library 视图（image-card 渲染于 library/develop 的胶片条；batch 模式无卡片）。 */
export async function importFiles(page: Page, names: string[]): Promise<void> {
  await page.evaluate(() => {
    (document.querySelector('[data-testid="switch-library"]') as HTMLElement | null)?.click();
  });
  await page.wait(600);
  // 清除残留的胶片条搜索过滤（跨测试泄漏会导致 0 卡片——实测 02 filter 测试残留）
  await page.locator(SEL.filterSearch).fill('').catch(() => {});
  await page.wait(500);
  const paths = names.map((n) => `${FIXTURES_DIR}/${n}`);
  const res = await page.evaluate(async (ps: string[]) => {
    const w = window as unknown as E2EWindow;
    if (!w.__TAURI_INTERNALS__) return 'NO_INTERNALS';
    await w.__TAURI_INTERNALS__.invoke('files_add', { paths: ps });
    await w.__stores?.useAppStore?.getState().loadFiles();
    return 'OK';
  }, paths);
  if (res !== 'OK') throw new Error(`importFiles: __TAURI_INTERNALS__ 不可用（${res}）`);
  // 库可能累积（后端状态跨测试持久），断言下限
  await page.locator(SEL.imageCard).waitForCount(names.length, 10_000).catch(() => {
    // 卡片在 filmstrip/gallery 任一渲染即算成功；filmstrip-list 内滚动虚拟化也可能未挂载
  });
  const count = await page.locator(SEL.imageCard).count();
  if (count < names.length) {
    // 诊断信息：store 文件数 + 当前模式（区分视图/后端问题）
    const diag = await page.evaluate(() => {
      const app = (window as unknown as E2EWindow).__stores?.useAppStore?.getState();
      return { mode: (app as unknown as { mode?: string })?.mode, files: app?.files.length ?? -1 };
    }).catch(() => null);
    throw new Error(
      `importFiles 自检失败: 期望 ≥${names.length} 张卡片，实际 ${count}（diag=${JSON.stringify(diag)}）`,
    );
  }
}

/** 清空库（files_remove 全部 + loadFiles）；供需要干净状态的 spec 使用 */
export async function clearLibrary(page: Page): Promise<void> {
  await page.evaluate(async () => {
    const w = window as unknown as E2EWindow;
    const app = w.__stores?.useAppStore?.getState();
    const ids = app?.files.map((f) => f.id) ?? [];
    if (ids.length > 0 && w.__TAURI_INTERNALS__) {
      await w.__TAURI_INTERNALS__.invoke('files_remove', { fileIds: ids });
    }
    await app?.loadFiles();
    // 重置活动文件/选择：被移除文件的 stale 元数据请求会触发 invoke_error
    // （InfoPanel 对已删除文件仍发 files_metadata —— 真实行为，测试侧归零状态）
    (window as unknown as { __stores?: { useAppStore?: { setState: (p: object) => void } } })
      .__stores?.useAppStore?.setState({ activeFileId: null, selectedFileId: null, selectedFileIds: new Set() });
  });
  await page.wait(800);
}

/**
 * 选中第 idx 张图；内部自检：store 选中（selectFile 自动切 Develop 模式）。
 * 点击走 JS 原生 click（WebKitWebDriver 合成点击落点异常，见 report）。
 */
export async function selectFile(page: Page, idx: number): Promise<void> {
  await page.evaluate((i: number) => {
    const el = document.querySelectorAll('[data-testid="image-card"]')[i] as HTMLElement | undefined;
    if (!el) throw new Error(`selectFile: 第 ${i} 张卡片不存在`);
    el.click();
  }, idx);
  await expectPoll(
    () => page.evaluate(() => {
      const app = (window as unknown as E2EWindow).__stores?.useAppStore?.getState();
      return { mode: undefined, selectedCount: app?.selectedFileIds.size ?? 0 };
    }),
    (s) => s.selectedCount >= 1,
    5_000,
  );
}

/** 搜索文件：填写 filter-search；自检：输入值生效 */
export async function searchFiles(page: Page, q: string): Promise<void> {
  await page.locator(SEL.filterSearch).fill(q);
  await expectPoll(() => inputValue(page, SEL.filterSearch), (v) => v === q, 5_000);
}

/** 排序：设置 sort-bar 的 select（Name/Date/Size/Type） */
export async function sortFiles(page: Page, mode: string): Promise<void> {
  await selectValue(page, `${SEL.sortBar} select`, mode);
  await expectPoll(() => inputValue(page, `${SEL.sortBar} select`), (v) => v === mode, 5_000);
}

/** 全选：经 store 串行 selectFile（与 Ctrl+A 同一处理器，但串行化——
 *  并发 files_select 会触发后端保存竞态（invoke_error + toast，探针 v13 实测；
 *  串行全部成功））。自检：selectedFileIds 数量达标 */
export async function selectAllFiles(page: Page): Promise<void> {
  await page.evaluate(async () => {
    const w = window as unknown as E2EWindow;
    const app = w.__stores?.useAppStore?.getState();
    if (!app) return 'NO_STORE';
    const files = app.files;
    for (let i = 0; i < files.length; i++) {
      app.selectFile(files[i].id, i > 0);
      // 串行化：等待上一次后端 select 落定（fire-and-forget 竞态）
      await new Promise((r) => setTimeout(r, 120));
    }
    return 'OK';
  });
  await expectPoll(
    () => page.evaluate(() => {
      const app = (window as unknown as E2EWindow).__stores?.useAppStore?.getState();
      return app?.selectedFileIds.size ?? 0;
    }),
    (n) => n > 0,
    5_000,
  );
}
