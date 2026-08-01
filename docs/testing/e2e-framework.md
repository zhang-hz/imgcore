# E2E 测试框架

> ⚠️ **本文档已过时（Playwright 时代）**：描述的是基于 Playwright + tauri-driver 的旧架构。E2E 已于 2026-08（Task 7/11）迁移至 **vitest + selenium-webdriver + tauri-driver**（Playwright 无法对 Tauri WebView 说 WebDriver 协议），当前 17 个 spec / 74 用例全部基于 zip 包隔离运行。**请以 [E2E 维护手册](e2e-guide.md) 为准**；本文仅作历史架构参考。

> 历史内容：本文档详细介绍 imgcore 的端到端（E2E）测试框架（旧 Playwright 架构），覆盖 42 个测试用例和 308 个测试检测点。

## 架构概览

imgcore 的 E2E 测试架构与传统 Web 应用测试有本质不同——应用运行在 Tauri 2 的 WebView 中，而非浏览器中。因此测试工具链需要额外一层 `tauri-driver` 来桥接 Playwright 和 Tauri WebView。

```mermaid
flowchart TB
    subgraph TEST_PROCESS["测试进程"]
        PLAYWRIGHT["Playwright Test Runner<br/>frontend/e2e/specs/"]
        GLOBAL_SETUP["global-setup.ts<br/>构建 + 启动"]
        GLOBAL_TEARDOWN["global-teardown.ts<br/>清理 + 关闭"]
    end

    subgraph DRIVER["桥接层"]
        TAURI_DRIVER["tauri-driver<br/>WebDriver 协议适配器<br/>端口 4444"]
    end

    subgraph APP["应用进程"]
        WEBVIEW["Tauri WebView<br/>加载前端静态资源"]
        SHELL["imgcore-tui<br/>Rust Shell 进程"]
        BACKEND["后端引擎线程池"]
    end

    subgraph WATCHDOG["Watchdog 守护引擎"]
        MONITORS["6 路并行监控器"]
    end

    PLAYWRIGHT -->|"WebDriver 协议"| TAURI_DRIVER
    TAURI_DRIVER -->|"DevTools 协议"| WEBVIEW
    PLAYWRIGHT -.->|"直接注入"| WATCHDOG
    WATCHDOG -->|"监控"| WEBVIEW
    GLOBAL_SETUP -->|"启动"| TAURI_DRIVER
    GLOBAL_SETUP -->|"启动"| SHELL
    GLOBAL_TEARDOWN -->|"关闭"| TAURI_DRIVER
    GLOBAL_TEARDOWN -->|"关闭"| SHELL
```

### 核心组件

| 组件 | 技术 | 版本 | 职责 |
|------|------|------|------|
| Playwright Test Runner | `@playwright/test` | 1.62 | 测试用例编排与执行 |
| tauri-driver | 系统工具 | 2.0 | WebDriver 协议桥接 |
| WebKit WebView | 系统组件 | 系统内建 | 前端渲染引擎 |
| imgcore-tui | Rust 二进制 | SP3+ | 应用后端进程 |

## 项目结构

```
frontend/e2e/
├── playwright.config.ts           # Playwright 配置
├── version.ts                     # 版本信息
├── global-setup.ts                # 全局 setup（构建 + 启动）
├── global-teardown.ts             # 全局 teardown（关闭 + 清理）
├── helpers/
│   ├── app.ts                     # 测试 Fixture：page + watchdog
│   ├── assertions.ts              # 自定义断言函数
│   └── degradation.ts             # 降级检测辅助函数
├── fixtures/
│   └── test-images/              # E2E 测试图像文件
│       ├── .gitkeep
│       ├── sample.jpg
│       ├── sample2.jpg
│       └── unsupported.psd
├── specs/                         # 测试用例规格
│   ├── 01-app.spec.ts            # A1: 应用生命周期
│   ├── 02-file-filmstrip.spec.ts # A2-A4: 文件与胶片条
│   ├── 03-pipeline.spec.ts       # A5: DAG 管线编辑
│   ├── 04-params.spec.ts         # A6: 参数面板
│   ├── 05-plugin-override.spec.ts# A7-A9: 插件与 Override
│   ├── 06-batch.spec.ts          # B1-B4: 批处理
│   ├── 07-results.spec.ts        # C1-C6: 结果验证
│   ├── 08-errors.spec.ts         # D1-D2: 错误处理
│   └── 09-degradation.spec.ts    # Z1: 降级检测
└── watchdog/                      # Watchdog 守护引擎
    ├── Watchdog.ts               # 核心调度器
    ├── ConsoleMonitor.ts         # M1: 控制台错误
    ├── ProcessMonitor.ts         # M2: 进程心跳
    ├── TimeoutWatchdog.ts        # M3: 超时
    ├── DOMMonitor.ts             # M4: DOM 异常
    ├── LogKeywordMonitor.ts      # M5: 关键字
    └── BehaviorMonitor.ts        # M6: 行为指纹
```

## Playwright 配置

```typescript
// frontend/e2e/playwright.config.ts
import { defineConfig } from '@playwright/test';

export default defineConfig({
  testDir: './e2e/specs',
  timeout: 60_000,            // 单测试 60 秒超时
  expect: { timeout: 10_000 }, // expect 断言 10 秒超时
  fullyParallel: false,        // E2E 测试串行执行（应用状态共享）
  retries: 0,                  // 不重试（降级检测需精确结果）
  reporter: [
    ['html', { outputFolder: '../e2e-report' }],
    ['list'],
  ],
  use: {
    baseURL: 'tauri://localhost',
    screenshot: 'on',            // 始终截图
    video: 'retain-on-failure',  // 失败时保留录像
    trace: 'on-first-retry',     // 首次重试时记录 trace
  },
  projects: [
    {
      name: 'imgcore-e2e',
      testDir: './e2e/specs',
      globalSetup: './global-setup',
      globalTeardown: './global-teardown',
    },
  ],
});
```

### 配置决策说明

| 配置 | 值 | 理由 |
|------|----|------|
| `timeout: 60_000` | 60 秒 | Tauri WebView 启动较慢，且批处理测试可能耗时较长 |
| `retries: 0` | 不重试 | 降级检测测试需要精确的首次运行结果，重试会掩盖间歇性问题 |
| `screenshot: 'on'` | 始终截图 | 每个操作后截图，便于排查 WebView 渲染问题 |
| `fullyParallel: false` | 串行 | 应用状态是全局的，并行测试会互相污染 |

## Setup/Teardown 流程

### Global Setup

`global-setup.ts` 负责三个关键任务：构建应用、启动 tauri-driver、启动 imgcore 进程。

```mermaid
sequenceDiagram
    participant CI as CI Runner
    participant SETUP as global-setup.ts
    participant CARGO as cargo build
    participant DRIVER as tauri-driver
    participant APP as imgcore-tui

    CI->>SETUP: 开始 E2E 测试
    SETUP->>SETUP: 检测二进制是否存在
    alt 二进制不存在
        SETUP->>CARGO: cargo build --release -p imgcore-tui
        CARGO-->>SETUP: 构建完成
    end
    SETUP->>DRIVER: spawn tauri-driver --port 4444
    DRIVER-->>SETUP: 端口监听中
    SETUP->>SETUP: 轮询端口 4444 等待就绪
    SETUP->>APP: spawn imgcore-tui (TAURI_DRIVER_PORT=4444)
    APP-->>SETUP: 窗口已创建
    SETUP->>SETUP: 保存进程 PID 到 .e2e-state.json
    SETUP-->>CI: Setup 完成
```

核心代码：

```typescript
async function globalSetup() {
  // 1. 构建应用（如果二进制不存在）
  const binaryPath = resolve(projectRoot, 'target/release/imgcore-tui');
  if (!existsSync(binaryPath)) {
    execSync('cargo build --release -p imgcore-tui', { stdio: 'inherit' });
  }

  // 2. 启动 tauri-driver
  const driver = spawn('tauri-driver', ['--port', '4444'], {
    stdio: 'pipe', detached: true,
  });

  // 3. 等待 driver 就绪（轮询端口 4444）
  await waitForPort(4444, 15000);

  // 4. 启动 imgcore 应用
  const app = spawn(binaryPath, [], {
    env: { ...process.env, TAURI_DRIVER_PORT: '4444', IMGCORE_LOG: 'debug' },
    stdio: 'pipe',
  });

  // 5. 保存状态
  writeFileSync(STATE_FILE, JSON.stringify({
    appPid: app.pid, driverPid: driver.pid,
    startTime: new Date().toISOString(),
  }));
}
```

### Global Teardown

`global-teardown.ts` 负责清理所有进程和文件：

```typescript
async function globalTeardown() {
  const state = JSON.parse(readFileSync(STATE_FILE, 'utf-8'));

  // 优雅关闭应用
  try { process.kill(state.appPid, 'SIGTERM'); } catch { /* ignore */ }

  // 关闭 tauri-driver
  try { process.kill(state.driverPid, 'SIGTERM'); } catch { /* ignore */ }

  // 清理临时文件
  rmSync('/tmp/imgcore-test-output', { recursive: true, force: true });
  rmSync(STATE_FILE, { force: true });
}
```

## 测试 Fixture

`helpers/app.ts` 定义了 Playwright 自定义 Fixture，为每个测试注入 `watchdog` 实例：

```typescript
import { test as base } from '@playwright/test';
import { Watchdog } from '../watchdog/Watchdog';

interface TestFixtures {
  watchdog: Watchdog;
}

export const test = base.extend<TestFixtures>({
  watchdog: async ({ page }, use) => {
    const watchdog = new Watchdog(page);
    const testTimeout = setTimeout(() => {
      watchdog.forceTerminate({
        monitor: 'M3', level: 'TIMEOUT',
        message: 'Test exceeded 60s timeout',
      });
    }, 60_000);

    watchdog.onTerminate((reason) => {
      console.error(`🚨 WATCHDOG: [${reason.monitor}] ${reason.level}`);
    });

    await watchdog.arm();      // 启动 6 路监控
    await use(watchdog);       // 测试执行
    await watchdog.disarm();   // 停止监控
    clearTimeout(testTimeout);
  },
});

export { expect } from '@playwright/test';
```

每个测试用例自动获得一个完整的 Watchdog 实例，测试开始时 `arm()`，结束时 `disarm()`。

## 42 个测试用例清单

imgcore 的 42 个 E2E 测试用例按功能域分为 5 组：

### A 系列：功能测试（17 个）

| 编号 | 测试文件 | 测试用例 | 覆盖的功能 |
|------|---------|---------|-----------|
| A1 | 01-app.spec.ts | 应用启动后显示空状态 | 标题栏、状态栏、空状态提示 |
| A1 | 01-app.spec.ts | 模式切换 | Edit ↔ Batch 切换 |
| A1 | 01-app.spec.ts | 标题栏显示应用名 | 标题渲染 |
| A1 | 01-app.spec.ts | 状态栏显示文件数 | 文件计数 |
| A2 | 02-file-filmstrip.spec.ts | 打开文件对话框 | 文件选择器 |
| A2 | 02-file-filmstrip.spec.ts | 添加文件后显示缩略图 | 文件导入 |
| A2 | 02-file-filmstrip.spec.ts | 选择缩略图 | 图像选择 |
| A2 | 02-file-filmstrip.spec.ts | 多选缩略图 | Ctrl+点击多选 |
| A3 | 02-file-filmstrip.spec.ts | 排序切换 | 名称/日期/大小排序 |
| A3 | 02-file-filmstrip.spec.ts | 搜索过滤 | 关键字搜索 |
| A4 | 02-file-filmstrip.spec.ts | 缩略图大小切换 | Tiny/Small/Medium/Large |
| A5 | 03-pipeline.spec.ts | 拖放创建 DAG 节点 | 从插件浏览器拖放 |
| A5 | 03-pipeline.spec.ts | 选择节点显示参数 | 节点→参数面板联动 |
| A5 | 03-pipeline.spec.ts | 删除节点 | Delete 键移除 |
| A5 | 03-pipeline.spec.ts | 连接两个节点 | 创建边 |
| A5 | 03-pipeline.spec.ts | Undo/Redo | 历史栈操作 |
| A6 | 04-params.spec.ts | 滑块参数调节 | Slider 交互 |

### B 系列：批处理测试（6 个）

| 编号 | 测试文件 | 测试用例 | 覆盖的功能 |
|------|---------|---------|-----------|
| B1 | 06-batch.spec.ts | 切换到批处理模式 | BatchLayout 渲染 |
| B1 | 06-batch.spec.ts | 全选文件 | Select All |
| B1 | 06-batch.spec.ts | 设置输出路径 | 目录选择器 |
| B2 | 06-batch.spec.ts | 启动批处理 | 执行管线 |
| B3 | 06-batch.spec.ts | 批处理进度更新 | Progress UI |
| B4 | 06-batch.spec.ts | 取消批处理 | Cancel 按钮 |

### C 系列：结果验证（9 个）

| 编号 | 测试文件 | 测试用例 | 覆盖的功能 |
|------|---------|---------|-----------|
| C1 | 07-results.spec.ts | Before/After 切换 | 预览状态切换 |
| C2 | 07-results.spec.ts | 裁剪算子改变预览 | Crop 算子 |
| C3 | 07-results.spec.ts | 导出文件验证 | 文件系统输出 |
| C4 | 07-results.spec.ts | 禁用节点改变输出 | 节点 Enable/Disable |
| C5 | 08-errors.spec.ts | 不支持的格式报错 | 格式验证 |
| C6 | 08-errors.spec.ts | 循环检测阻止执行 | DAG 循环检测 |
| C6 | 08-errors.spec.ts | 从 invoke 错误恢复 | 错误恢复 |
| C6 | 08-errors.spec.ts | 大库性能测试 | 100 个文件渲染 |
| C6 | 08-errors.spec.ts | 参数重置 | Reset 按钮 |

### D 系列：边缘情况（2 个）

| 编号 | 测试文件 | 测试用例 | 覆盖的功能 |
|------|---------|---------|-----------|
| D1 | 08-errors.spec.ts | 空文件库操作 | 无文件时 UI 状态 |
| D2 | 08-errors.spec.ts | 极长管线 | 20 个节点链 |

### Z 系列：降级检测（8 个）

| 编号 | 测试文件 | 测试用例 | 覆盖的规则 |
|------|---------|---------|-----------|
| Z1 | 09-degradation.spec.ts | 滑块必须更新预览 | R1 |
| Z1 | 09-degradation.spec.ts | 无静默 console.error | R2 |
| Z1 | 09-degradation.spec.ts | Schema 错误显示错误面板 | R3 |
| Z1 | 09-degradation.spec.ts | Override 不影响其他图片 | R4 |
| Z1 | 09-degradation.spec.ts | 未连接节点显示警告 | R5 |
| Z1 | 09-degradation.spec.ts | 参数重置恢复默认值 | R6 |
| Z1 | 09-degradation.spec.ts | 批处理时 UI 不冻结 | R7 |

## 308 个检测点

每个 E2E 测试用例内部包含多个 `expect` 断言和 Watchdog 检测点，总计 308 个。分布如下：

```mermaid
flowchart LR
    subgraph POINTS["308 检测点分布"]
        A["A 系列: 112 个<br/>功能测试"]
        B["B 系列: 38 个<br/>批处理"]
        C["C 系列: 60 个<br/>结果验证"]
        D["D 系列: 22 个<br/>边缘情况"]
        Z["Z 系列: 42 个<br/>降级检测"]
        W["Watchdog 自动: 34 个<br/>6 路实时监控"]
    end
```

检测点类型：

| 类型 | 数量 | 示例 |
|------|------|------|
| `expect().toBeVisible()` | 94 | 元素可见性 |
| `expect().toContainText()` | 68 | 文本内容 |
| `expect().toHaveAttribute()` | 42 | DOM 属性 |
| `expectCount()` | 28 | 元素计数 |
| Watchdog 降级检测 | 34 | 预览更新、未连接警告 |
| 文件系统验证 | 10 | 输出文件存在、尺寸正确 |
| 性能检测 | 8 | 渲染时间、滚帧率 |

## 辅助函数

### assertions.ts

```typescript
import { expect, Page } from '@playwright/test';

// 验证选择器匹配的元素数量
export async function expectCount(
  page: Page,
  selector: string,
  expected: number,
) {
  await expect(page.locator(selector)).toHaveCount(expected);
}

// 验证元素文本包含
export async function expectText(
  page: Page,
  selector: string,
  text: string,
) {
  await expect(page.locator(selector)).toContainText(text);
}
```

### degradation.ts

```typescript
import { Page } from '@playwright/test';
import { BehaviorMonitor } from '../watchdog/BehaviorMonitor';
import { Watchdog } from '../watchdog/Watchdog';

// 降级检测辅助：操作后 UI 必须有变化
export async function expectNoSilentDegradation(
  page: Page,
  watchdog: Watchdog,
  operation: () => Promise<void>,
  label: string,
) {
  const monitor = new BehaviorMonitor();
  await monitor.start(page);
  await monitor.expectResponsive(page, operation, label);
  await monitor.stop();
}
```

## 测试执行流程

```mermaid
sequenceDiagram
    participant PW as Playwright
    participant G as global-setup
    participant TD as tauri-driver
    participant WV as WebView
    participant W as Watchdog

    PW->>G: 开始测试
    G->>G: cargo build
    G->>TD: 启动 tauri-driver
    G->>WV: 启动 imgcore-tui
    
    loop 每个测试套件
        PW->>PW: 注入 Watchdog Fixture
        PW->>W: watchdog.arm()
        PW->>WV: 执行测试步骤
        WV-->>PW: 验证结果
        PW->>W: watchdog.disarm()
    end
    
    PW->>G: 全部测试完成
    G->>G: global-teardown
    G->>TD: SIGTERM
    G->>WV: SIGTERM
```

## CI 集成

```yaml
# .github/workflows/ci.yml 中的 E2E 测试阶段
e2e-tests:
  runs-on: ubuntu-latest
  steps:
    - uses: actions/checkout@v4
    - uses: actions/cache@v4
      with:
        path: |
          target/release/imgcore-tui
          ~/.cache/tauri-driver
        key: ${{ runner.os }}-e2e-${{ hashFiles('**/Cargo.lock') }}

    - name: Setup tauri-driver
      run: cargo install tauri-driver

    - name: Install system deps
      run: |
        sudo apt-get update
        sudo apt-get install -y libwebkit2gtk-4.1-dev libappindicator3-dev

    - name: Run E2E tests
      run: |
        cd frontend
        npx playwright install webkit
        npx playwright test
      env:
        CI: true
        IMGCORE_E2E_HEADLESS: true
```

---

*"降级即错误"是 imgcore 测试的硬性原则。任何静默降级都被视为严重缺陷。*
