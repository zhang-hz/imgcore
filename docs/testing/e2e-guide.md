# E2E 维护手册

> 最后更新：2026-08-01（T8；基于 Task 7/11/12 迁移与全量回归的实际状态）
> 来源规格：2026-07-31 backend-real-packaging 设计 §12.10
> 相关主题：[测试策略](../testing/) · [路径指纹验收清单](../dev/verification.md) · [命令参考](../api/commands.md)

> ⚠️ 旧文档 `e2e-framework.md` 描述的是 **Playwright 时代**的架构（Playwright 无法对 Tauri WebView 说 WebDriver 协议），已过时。**本文档是当前真实架构的唯一权威**。

## 1. 架构与数据流

```mermaid
flowchart TB
    subgraph TEST["测试进程（vitest）"]
        SPEC["specs/*.spec.ts<br/>vitest + expect 轮询"]
        SESSION["helpers/session.ts<br/>三件套 fixture"]
        ADAPTER["webdriver/adapter.ts<br/>E2EPage 封装"]
        WATCH["monitors/WatchdogFactory.ts<br/>M1-M9 全装配"]
    end
    subgraph DRIVER["桥接层"]
        TAURI["tauri-driver（:4444）"]
        WK["WebKitWebDriver（:4445）<br/>--target=应用 inspector"]
    end
    subgraph APP["应用（zip 解压，隔离运行）"]
        WEBVIEW["Tauri WebView"]
        STREAM["window.__E2E_LOG_STREAM<br/>useLogStore 快照"]
        BACKEND["imgcore 后端<br/>日志环 log_buffer"]
    end
    SPEC --> SESSION --> ADAPTER -->|WebDriver 协议| TAURI --> WK --> WEBVIEW
    WATCH -->|"evaluate 轮询（300ms 游标）"| STREAM
    BACKEND -->|"log_entry 事件（200ms 桥）"| STREAM
```

关键事实：

- **运行器**：vitest（`frontend/e2e/vitest.config.ts`），**非 Playwright**。`npm run test:e2e` 即 `vitest run --config e2e/vitest.config.ts`。Playwright 相关脚本（`test:e2e:playwright` 等）与 `playwright.config.ts` 为遗留，勿用于真实 E2E。
- **驱动链**：`tauri-driver`（WebDriver 适配，:4444）→ `WebKitWebDriver`（WebKitGTK 自动化，:4445，`--target` 连入应用 webview）。应用侧需 `TAURI_WEBVIEW_AUTOMATION=true`（tauri-runtime-wry 判定）。
- **隔离**：global-setup 从 `release/imgcore-0.1.0-linux-x64.zip` 解压到 `frontend/e2e/.e2e-run/app/`，以解压目录为 cwd 启动（实测应用以启动目录为 cwd——状态文件与批处理输出落在该目录）；`XDG_DATA_HOME=.e2e-run/data`（app data 隔离）；fixture 校验（SHA-256 vs manifest）不通过则自动重新生成。
- **单实例**：`fileParallelism=false` + 单 worker——全部 spec 串行共享一个 WebDriver 会话与应用实例。
- **零延迟证据通道**：`window.__E2E_LOG_STREAM`——前端 `useLogStore` 的 append-only 快照（cap 2000），后端日志经 `log_entry` 事件（200ms 增量桥）汇入。E2E 断言与监控（M7 LogMonitor，300ms 游标轮询）都读它。
- **全局断言（AND）**：`session.ts` 的 `afterEach` 对**本测试增量**（beforeEach 快照流长度）断言——error 级日志 / `degraded` / 监控告警任一出现即失败；预期错误测试用 `expectErrors()` 豁免。
- **版本**：`e2e/version.ts` 声明 `compatibleApp: '>=0.1.0 <0.3.0'`；zip 实际版本由 global-setup 经 `cargo metadata` 动态解析（单一来源 Cargo.toml）。

## 2. 编写新测试（模板）

```typescript
// frontend/e2e/specs/XX-<主题>.spec.ts
import { describe, it } from 'vitest';
import { page, expectVisible, expectPoll, expectCount } from '../helpers/session';
import { SEL } from '../selectors';
import { importFiles, selectFile, addNode, setParam } from '../actions';
import { expectLogChain } from '../actions/asserts';

describe('XX: <主题>', () => {
  it('<行为>', async () => {
    const before = (await page.evaluate(() =>
      (window as unknown as { __E2E_LOG_STREAM?: unknown[] }).__E2E_LOG_STREAM ?? [])).length;

    await importFiles(page, ['gradient-1920x1080.png']);   // 复用既有 action
    await selectFile(page, 0);                             // 组合既有 action
    await expectVisible(page, SEL.previewImg, 10_000);

    // 指纹断言（增量窗口）：
    await expectPoll(async () => {
      const stream = await page.evaluate(() =>
        (window as unknown as { __E2E_LOG_STREAM?: Array<{ code?: string; level?: string }> }).__E2E_LOG_STREAM ?? []);
      return stream.slice(before).some((e) => e.code === 'decode_done');
    }, (v) => v === true, 20_000);
  });
});
```

流程（spec §12.10）：

1. **复用优先**：先查 `actions/`（files/pipeline/batch/asserts）是否已有覆盖；组合到 `sequences/`（`runSequence` 步进带日志尾与告警上下文）。
2. **新增 action 走"原语三步骤"**（见下节），并在 action 内做内部自检（断言自己刚完成的状态，如卡片数 +1），让失败点靠近原语。
3. **监控自动覆盖**：M1-M9 由 session.ts 的 `beforeEach` 全装配（`armFullWatchdog`），无需测试自己挂监控；测试只需遵守"不产生意外 error/degraded 日志"。
4. **冒烟**：改完先跑 `npx vitest run --config e2e/vitest.config.ts specs/XX-xxx.spec.ts` 单文件；全量前跑 `00-smoke` 确认应用/驱动链正常。
5. **归因**：失败先看是 ① 断言/时序问题（重试或轮询不足）、② 监控误报（M1-M9 触发）、③ 产品 bug（记录+最小修复，与 controller 裁决）、④ 环境（驱动未起/zip 过期/fixture 缺失）——分类见 §7 故障排查。

## 3. 原语（action）编写模板

原语 = 一次真实用户交互的封装（`actions/*.ts`，签名 `(page: E2EPage, ...) => Promise<void>`）。三步骤 + 内部自检：

```typescript
// frontend/e2e/actions/pipeline.ts
export async function setParam(
  page: E2EPage,
  key: string,
  value: number | string,
  opts?: { rowIndex?: number },
): Promise<void> {
  // 1. 定位（真实 DOM；参数行按 schema key/label 文本定位——无 per-param testid）
  const rows = page.locator(`${SEL.paramRow}`).nth(opts?.rowIndex ?? 0);
  await rows.waitForVisible(10_000);

  // 2. 交互（一律 JS 原生 click / 赋值 + 事件派发——WebKit 合成点击/空 fill 有坑，见 §8）
  const input = rows.locator('input');
  await input.fill(String(value));

  // 3. 内部自检：读回值一致（失败点靠近原语，不等到 spec 断言）
  const readback = await input.attr('value');
  if (readback !== String(value)) throw new Error(`setParam readback mismatch: ${readback} != ${value}`);
}
```

约束：

- **evaluate 函数必须自包含**：传给 `page.evaluate` 的函数若引用模块绑定（SEL、import 的 helper），vite 会转成 `__vite_ssr_import_X__` 引用并序列化进页面 → 页面端 ReferenceError。只允许参数 + 字符串/数字字面量（门禁允许双引号字面量）。
- 一律函数形式 evaluate（WebKit 字符串形式无 return 包装，返回 null）。
- 交互用 `jsClick` / `inputValue` / `selectValue`（`helpers/ui.ts`）——JS 原生 click 走真实 React onClick；WebKitWebDriver 合成点击在部分元素落点异常。
- 新原语需在文件头注释里说明"真实链路"（对应哪个 IPC/事件），并在 `actions/index.ts` 导出。

## 4. 监控扩展（M1-M9）

- M1-M6：`watchdog/`（Watchdog.arm() 内置：Console/Behavior/DOM/LogKeyword/Process/Timeout）。**已知差距**：WebDriver 无控制台事件通道，ConsoleMonitor 静态缓冲区恒空（M1 自测文档化了这一点）。
- M7-M9：`monitors/`（LogMonitor / EventStallMonitor / UnexpectedToastMonitor），由 `WatchdogFactory.armFullWatchdog` 装配——工厂侧 500ms tick 把触发态 forward 到 `watchdog.forceTerminate`（不触碰 watchdog/ 内部私有数组）。

扩展新监控：

```typescript
// frontend/e2e/monitors/MyMonitor.ts
import { BaseMonitor, type TerminateReason } from '../watchdog/Watchdog';
import type { E2EPage as Page } from '../webdriver/adapter';

export class MyMonitor extends BaseMonitor {
  async start(page: Page) {
    // 轮询 page.evaluate(...)（自包含函数）或 DOM；条件满足时：
    //   this.trigger({ monitor: 'M10', level: 'ERROR', message: '...' });
  }
  async stop() { /* 清定时器 */ }
}
```

然后加入 `monitors/WatchdogFactory.ts` 的 `extra` 数组（`armFullWatchdog`），并写一个 `specs/12-watchdog-self.spec.ts` 风格的自测（直接实例验证算法 + 武装实例行为）。

## 5. UI 变更维护流程

| 变更 | 动作 |
|------|------|
| 新增/改名 DOM testid | ① 运行应用探测真实 DOM（`querySelectorAll('[data-testid]')` dump，或 00-smoke 的 probe 测试）→ ② 更新 `e2e/selectors.ts`（只保留真实存在的 key；命名 `{view}_{element}_{state}`）→ ③ 全量跑一遍确认无 Selenium 定位失败 |
| 交互行为变更 | 更新对应 `actions/` 原语（保持"真实链路"注释）；spec 断言随行为调整（如按钮变禁用） |
| 应用版本/打包 | `version.ts` 的 `compatibleApp` 范围；zip 由 global-setup 按 Cargo.toml 版本自动构建/解压 |
| fixture 图像 | 编辑 `frontend/e2e/fixtures/generate-fixtures.py`（PIL 幂等生成，manifest.json SHA-256 校验，`--force` 强制重建），运行 `python3 generate-fixtures.py` |
| IPC 契约 | 命令名 snake_case 由 `scripts/check-ipc-contract.sh` 门禁校验 |

## 6. 门禁

```bash
cd frontend
npx tsc --noEmit -p e2e/tsconfig.json      # E2E 独立类型检查（0 错误）
grep -rn "data-testid" e2e/specs/ | grep -v "SEL\." | wc -l   # 0：无裸选择器字面量
grep -rn "test-images" e2e/specs/ | wc -l                     # 0：旧 fixture 路径已迁移
npm run test:e2e                                              # 全量（17 spec / 74 用例）
```

## 7. 故障排查

| 症状 | 原因与处置 |
|------|-----------|
| `tauri-driver start timeout on :4444` | tauri-driver 未安装/未在 PATH（`tauri-driver --help` 验证）；端口被占（换端口或 `pkill tauri-driver`）；应用侧 `TAURI_WEBVIEW_AUTOMATION` 未生效 |
| `Session not created: ... WebKitGTK` | WebKitWebDriver 未安装（WebKitGTK 2.40+）；`WEBKIT_DISABLE_COMPOSITING_MODE=1` 可缓解部分渲染问题；无 DISPLAY 环境（需要 X/Wayland） |
| zip 版本不符 / 陈旧 | global-setup 只在 zip 缺失时构建（`bash scripts/package.sh`）；改过 Rust/前端后要删旧 zip 或手动重跑 package.sh（zip 时间戳 vs `git log` 交叉核对） |
| `fixture ... sha256 mismatch` | fixture 与 manifest 不符 → 自动重新生成（需 Pillow）；`python3 generate-fixtures.py --force` 手工重建 |
| 应用 cwd 产物（`imgcore-state.json`、批处理输出） | 正常：应用以启动目录为 cwd（.e2e-run/app/）；global-setup 已清理残留；输出断言在 `.e2e-run` 与 `frontend/` 双路径查找 |
| 断言超时（60s） | 区分：轮询不足（用 `expectPoll` 放宽）；监控 M3 超时强制终止（看 `🚨 WATCHDOG` 输出）；元素真的不存在（用 00-smoke probe 核对 testid） |
| `StaleElementReferenceError` | React 重渲染竞态 → adapter 已对 click/fill 内置重查重试；自定义定位建议重新查询 DOM |
| 失败归因分类 | ① 断言/时序 → 修测试；② 监控告警 → 修测试或豁免（`expectErrors()` 仅用于预期错误场景）；③ 产品 bug → 记录 + 最小修复（既有先例：DAG 崩溃、send-to-batch 竞态、窗口尺寸）；④ 环境 → 按本表处置 |

## 8. WebDriver 怪癖档案（迁移实测归档）

来源：Task 11 迁移报告 §7.5（15 轮迭代实测），维护时务必遵守：

1. **vite SSR 绑定注入**：evaluate 函数引用模块绑定 → 页面端 `ReferenceError: __vite_ssr_import_X__`。函数必须自包含（仅参数 + 字面量）。
2. **WebKit executeScript 字符串形式无 return 包装** → 返回 null；一律函数形式。
3. **WebKit isDisplayed 对 Fluent Tab 间歇性 false**（rect 78x44、visibility visible 仍 false）→ 设置对话框标签以存在性 + 非零尺寸断言。
4. **WebKit 合成点击落点异常**（标题栏拖拽区等）→ 交互一律 JS 原生 click（`jsClick`，走真实 React onClick）。
5. **WebKit sendKeys 对空文本报 "Missing text parameter"**；`clear()`/JS 赋值不触发 React onChange → 空值 fill 用 Control+A+Backspace 真实按键。
6. **React 重渲染竞态**（`StaleElementReferenceError` / "Element is not focusable"）→ adapter click/fill 重试；首击触发视图切换后第二击必须重新查询 DOM。
7. **后端 files_select 并发竞态**（4 并发 3 失败；串行全过）→ `selectAllFiles` 串行化。
8. **override ToggleButton 状态跨测试遗留**（ON 态再点一次变 OFF）→ 测试确保最终为 ON。
9. **异步 drop 迟到节点** → 节点计数用 `>=` 轮询 + 落定等待；跨测试累积用相对计数（beforeEach 快照）。

## 9. 版本对齐

| 组件 | 版本/约束 | 说明 |
|------|-----------|------|
| vitest | ^4.1.10（devDep） | 4.x 移除 globalTeardown 配置项 → `global-setup.vitest.ts` 包装返回 teardown 函数 |
| selenium-webdriver | ^4.46.0（devDep） | WebDriver 客户端；`@types/selenium-webdriver` 对齐 |
| tauri-driver | 系统工具（2.x） | WebDriver 协议适配器，:4444 |
| WebKitWebDriver | WebKitGTK（系统） | 原生驱动，:4445，`--target=<app inspector 端口>` |
| @playwright/test | 遗留 devDep | 仅保留旧脚本引用，真实 E2E 不用 |
| 应用版本 | Cargo.toml 单一来源 | `version.ts` 的 `compatibleApp` 须覆盖；zip 名 fallback `imgcore-0.1.0-linux-x64.zip` |

## 10. 关键文件地图

| 文件 | 职责 |
|------|------|
| `e2e/vitest.config.ts` | 运行器配置（单 worker、串行、60s 超时、180s 钩子） |
| `e2e/global-setup.ts` / `global-setup.vitest.ts` | zip 构建/解压、隔离准备、驱动与应用启动、`.e2e-state.json` |
| `e2e/global-teardown.ts` | 终止应用/驱动、证据归档到 `e2e-report/<ts>/` |
| `e2e/helpers/session.ts` | 三件套 fixture（会话、M1-M9 装配、afterEach 全局 AND） |
| `e2e/helpers/ui.ts` | jsClick / inputValue / selectValue / ctrlClick |
| `e2e/helpers/env.ts` | 路径常量（ROOT / E2E_RUN_DIR / FIXTURES_DIR / OUTPUT_DIR）+ `E2ELogEntry` 类型 |
| `e2e/webdriver/adapter.ts` | E2EPage/E2ELocator 封装（重试、fill 语义、evaluate） |
| `e2e/webdriver/expect.ts` | WebDriver 版轮询断言 |
| `e2e/selectors.ts` | data-testid 集中管理（唯一真实来源） |
| `e2e/actions/` | 操作原语（files/pipeline/batch/asserts，index 统一出口） |
| `e2e/sequences/` | 组合序列（composer：runSequence/when/repeat；presets） |
| `e2e/monitors/` | M7-M9（LogMonitor/EventStallMonitor/UnexpectedToastMonitor）+ WatchdogFactory |
| `e2e/watchdog/` | M1-M6 基座（Watchdog/base + 6 个内置监控） |
| `e2e/fixtures/` | generate-fixtures.py + real/（1920×1080 渐变压测图 ×4 格式 + manifest.json） |
| `e2e/version.ts` | 版本对齐声明 |
| `e2e/specs/` | 17 个 spec（00-smoke 冒烟；10-backend-real 路径指纹；11-sequence；12-watchdog-self） |
