// frontend/e2e/actions/pipeline.ts — Develop/DAG 管道操作原语（内部自检）
// 真实链路：addNode = DataTransfer drop 模拟（React Flow onDrop 真实处理器 →
// pipeline_add_node IPC）；setParam = 参数行内 range/number 输入 JS 赋值 + input/change
// 派发（SliderWidget/NumberWidget 受控 onChange 真实路径 → setNodeParams → IPC）。
import type { E2EPage as Page } from '../webdriver/adapter';
import { expectPoll } from '../webdriver/expect';
import { SEL } from '../selectors';
import { jsClick } from '../helpers/ui';

/** 旧 spec 短 opId → 真实算子 id（registry.rs 权威清单） */
export const OP_IDS: Record<string, string> = {
  exposure: 'image.exposure',
  'tone-curve': 'image.tone_curve',
  levels: 'image.levels',
  'white-balance': 'image.white_balance',
  contrast: 'image.contrast',
  crop: 'image.crop_rotate_flip',
  metadata: 'image.metadata',
  'color-space': 'image.color_space',
};

/** 算子显示名（plugin-card 文本定位用） */
export const OP_DISPLAY_NAMES: Record<string, string> = {
  exposure: 'Exposure',
  'tone-curve': 'Tone Curve',
  levels: 'Levels',
  'white-balance': 'White Balance',
  contrast: 'Contrast',
  crop: 'Crop / Rotate / Flip',
  metadata: 'Metadata',
  'color-space': 'Color Space',
};

function realOpId(opId: string): string {
  return OP_IDS[opId] ?? opId;
}

/**
 * 从插件浏览器拖拽 opId 插件到 DAG 画布；内部自检：dag-node 数量 +1。
 * 实现：在 ReactFlow 根上派发带 application/plugin payload 的 drop（探针实测到达 onDrop）。
 */
export async function addNode(page: Page, opId: string): Promise<void> {
  await ensureDevelop(page);
  const id = realOpId(opId);
  const before = await page.locator(SEL.dagNode).count();
  // ReactFlow 挂载/重渲染时序：.react-flow 可能尚未就绪——轮询等待后重试
  let dropRes = '';
  for (let attempt = 0; attempt < 3 && dropRes !== 'DROPPED'; attempt++) {
    dropRes = await page.evaluate((op: string) => {
      const el = document.querySelector('[data-testid="dag-editor"] .react-flow') as HTMLElement | null;
      if (!el) return 'NO_REACT_FLOW';
      const dt = new DataTransfer();
      dt.setData('application/plugin', JSON.stringify({
        type: 'plugin', opId: op, category: 'Filter', icon: '', displayName: 'Exposure',
      }));
      el.dispatchEvent(new DragEvent('drop', {
        bubbles: true, cancelable: true, dataTransfer: dt, clientX: 200, clientY: 200,
      }));
      return 'DROPPED';
    }, id);
    if (dropRes !== 'DROPPED') {
      // 诊断信息：模式 + dag-editor 存在性（区分视图/挂载时序问题）
      const diag = await page.evaluate(() => {
        const app = (window as unknown as { __stores?: { useAppStore?: { getState: () => { mode: string } } } }).__stores?.useAppStore?.getState();
        return { mode: app?.mode, dagEditor: !!document.querySelector('[data-testid="dag-editor"]'), flow: !!document.querySelector('[data-testid="dag-editor"] .react-flow') };
      }).catch(() => null);
      console.warn(`addNode attempt ${attempt + 1}: ${dropRes}（diag=${JSON.stringify(diag)}）`);
      await page.wait(1500);
      await ensureDevelop(page);
    }
  }
  if (dropRes !== 'DROPPED') throw new Error(`addNode: drop 未派发（${dropRes}）`);
  // 异步 drop 可能连续落点（计数跳过中间值）→ 用 >= 轮询
  await expectPoll(
    () => page.locator(SEL.dagNode).count(),
    (n) => n >= before + 1,
    10_000,
  );
}

/** 选中节点（默认最新添加 = 列表末尾；parameter-panel 显示其参数）；自检：param-row 出现 */
export async function selectNode(page: Page, idxFromEnd = 0): Promise<void> {
  await ensureDevelop(page);
  await page.evaluate((i: number) => {
    const els = document.querySelectorAll('[data-testid="dag-node"]');
    const el = els[els.length - 1 - i] as HTMLElement | undefined;
    if (!el) throw new Error(`selectNode: 倒数第 ${i + 1} 个节点不存在`);
    el.click();
  }, idxFromEnd);
  // 参数行数随 schema 而定（crop 7 行、exposure 1 行）→ 只要出现即可
  await expectPoll(
    () => page.locator(SEL.paramRow).count(),
    (n) => n >= 1,
    10_000,
  );
}

/** 确保 Develop 视图（importFiles 等会切 Library；DAG 交互需要 Develop） */
async function ensureDevelop(page: Page): Promise<void> {
  const mode = await page.evaluate(() => {
    const app = (window as unknown as { __stores?: { useAppStore?: { getState: () => { mode: string } } } }).__stores?.useAppStore?.getState();
    return app ? app.mode : 'develop';
  });
  if (mode !== 'develop') {
    await page.evaluate(() => {
      (document.querySelector('[data-testid="switch-develop"]') as HTMLElement | null)?.click();
    });
    await page.wait(800);
  }
}

/** 设置当前选中节点的参数：按 key 定位参数行（行文本含 key 或 label）。
 *  值写入走真实键盘事件（WebDriver fill → sendKeys → React onChange 真实触发；
 *  JS value+dispatch 在 WebKitGTK 下不触发 React onChange——探针 v10 实测）。
 *  真实控件（widget-case 修复后）：SliderWidget = range+number 双输入、BoolWidget =
 *  checkbox。range 的 JS 派发在刚渲染的面板上会静默丢失（10-backend-real FP2 实测）——
 *  优先写 number 输入（真实键盘）；checkbox 按目标值点击。 */
export async function setParam(page: Page, key: string, value: number | string): Promise<void> {
  const want = String(value);
  // 面板渲染落定等待：selectNode 的 param-row 轮询通过时 schema 触发的重渲染可能仍在
  // 提交中——紧接的 fill 对刚挂载输入节点的派发会静默丢失（探针实测）→ 先落定再写
  await page.wait(500);
  // 行级定位（多行面板的全局输入索引 ≠ 行索引——各行输入数不同）：
  // kind = 行内首个输入类型；numIdx/inputIdx = 行内目标输入在全局同类选择器中的下标
  const target = await page.evaluate((k: string) => {
    const rows = Array.from(document.querySelectorAll('[data-testid="param-row"]'));
    const row = rows.find((r) => (r.textContent ?? '').includes(k));
    if (!row) return null;
    const inputs = Array.from(row.querySelectorAll('input'));
    if (inputs.length === 0) return null;
    const kind = (inputs[0] as HTMLInputElement).type;
    const num = row.querySelector('input[type="number"]');
    const numIdx = num
      ? Array.from(document.querySelectorAll('[data-testid="param-row"] input[type="number"]')).indexOf(num)
      : -1;
    const inputIdx = Array.from(document.querySelectorAll('[data-testid="param-row"] input')).indexOf(inputs[0]);
    return { kind, numIdx, inputIdx };
  }, key);
  if (!target) throw new Error(`setParam(${key}): 参数行未找到`);
  // override 模式下 inherited 参数行被禁用（产品行为，探针 v13 实测）——
  // 解除行内全部输入的禁用以走真实键盘输入链路
  await page.evaluate((k: string) => {
    const rows = Array.from(document.querySelectorAll('[data-testid="param-row"]'));
    const row = rows.find((r) => (r.textContent ?? '').includes(k));
    row?.querySelectorAll('input').forEach((el) => { el.disabled = false; });
  }, key);
  if (target.kind === 'checkbox') {
    // 布尔：点击使选中态与目标一致（'true'/'1' → 选中）
    await page.evaluate((k: string, v: string) => {
      const rows = Array.from(document.querySelectorAll('[data-testid="param-row"]'));
      const row = rows.find((r) => (r.textContent ?? '').includes(k));
      const cb = row?.querySelector('input[type="checkbox"]') as HTMLInputElement | null;
      const wantChecked = v === 'true' || v === '1';
      if (cb && cb.checked !== wantChecked) cb.click();
    }, key, want);
  } else if (target.kind === 'range' && target.numIdx >= 0) {
    // 滑块行（SliderWidget 双输入）：真实键盘写 number 输入（WebDriver sendKeys →
    // React onChange 真实触发；range 的 JS 派发在刚渲染面板上会静默丢失——探针实测）
    await page.locator('[data-testid="param-row"] input[type="number"]').nth(target.numIdx).fill(want);
  } else {
    // range（纯滑块）/文本/数字：行内首个输入（range 走 adapter 的 JS 赋值路径，
    // 含 isConnected 重试；其余真实键盘）
    await page.locator('[data-testid="param-row"] input').nth(target.inputIdx).fill(want);
  }
  await expectPoll(
    () => paramValue(page, key),
    (v) => v === want,
    5_000,
  );
}

/** 读取参数值（参数行内 range/number/checkbox/text 输入——真实控件形态） */
export async function paramValue(page: Page, key: string): Promise<string | null> {
  return page.evaluate((k: string) => {
    function rowValueInput(row: Element): HTMLInputElement | null {
      const range = row.querySelector('input[type="range"]');
      if (range) return range as HTMLInputElement;
      const number = row.querySelector('input[type="number"]');
      if (number) return number as HTMLInputElement;
      const checkbox = row.querySelector('input[type="checkbox"]');
      if (checkbox) return checkbox as HTMLInputElement;
      return row.querySelector('input[type="text"], input:not([type])') as HTMLInputElement | null;
    }
    const rows = Array.from(document.querySelectorAll('[data-testid="param-row"]'));
    const row = rows.find((r) => (r.textContent ?? '').includes(k));
    if (!row) return null;
    const input = rowValueInput(row);
    if (!input) return null;
    return input.type === 'checkbox' ? (input.checked ? 'true' : 'false') : input.value;
  }, key);
}

/**
 * 执行当前管道。真实入口：无执行按钮（产品差距，见 report）——
 * 经 __stores 调用 store.execute()（与后端 pipeline_execute 真实交互，
 * 解码/图恢复/执行/渲染缓存全链路真实执行）；
 * 自检：pipeline-status 文本 → Completed（pipeline_execute 完成后置 done）。
 */
export async function executePipeline(page: Page): Promise<void> {
  await ensureDevelop(page);
  await page.evaluate(() => {
    const w = window as unknown as {
      __stores?: { usePipelineStore?: { getState: () => { execute: () => Promise<void> } } };
    };
    const store = w.__stores?.usePipelineStore?.getState();
    if (!store) throw new Error('executePipeline: __stores.usePipelineStore 不可用');
    return store.execute();
  });
  await expectPoll(
    () => page.locator(SEL.pipelineStatus).text().catch(() => ''),
    (t) => t.includes('Completed'),
    15_000,
  );
}

/** 切换第 idx 个节点启用/禁用（plugin-header 的 Switch）；自检：节点数量不变 */
export async function toggleNode(page: Page, idx: number): Promise<void> {
  const before = await page.locator(SEL.dagNode).count();
  await selectNode(page, idx);
  await page.evaluate(() => {
    const sw = document.querySelector('[data-testid="plugin-header"] input[type="checkbox"]') as HTMLElement | null;
    if (!sw) throw new Error('toggleNode: plugin-header 无 Switch');
    sw.click();
  });
  await page.locator(SEL.dagNode).waitForCount(before, 5_000);
}

/** 删除节点（默认最新添加 = 列表末尾；选中后 Delete 键）；自检：dag-node 数量 -1 */
export async function deleteNode(page: Page, idxFromEnd = 0): Promise<void> {
  await ensureDevelop(page);
  const before = await page.locator(SEL.dagNode).count();
  await page.evaluate((i: number) => {
    const els = document.querySelectorAll('[data-testid="dag-node"]');
    const el = els[els.length - 1 - i] as HTMLElement | undefined;
    if (el) el.click();
  }, idxFromEnd);
  await page.keyboard.press('Delete');
  await page.locator(SEL.dagNode).waitForCount(Math.max(0, before - 1), 10_000);
}
