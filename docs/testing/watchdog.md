# Watchdog 守护引擎

> 本文档详细介绍 imgcore 的 Watchdog 守护引擎——6 路并行实时监控系统，在 E2E 测试执行过程中持续守护应用健康状态，并在检测到异常时触发 3 级终止机制。

## 概述

Watchdog 是 imgcore 测试框架中**区别于传统测试工具的核心创新**。它不是独立的测试工具，而是**嵌入在 E2E 测试运行过程中的实时守护系统**。每个 E2E 测试用例启动时自动 `arm()` Watchdog，结束时 `disarm()`。

```mermaid
flowchart TB
    subgraph TEST["测试执行"]
        START["测试开始"] --> ARM["watchdog.arm()"]
        ARM --> RUN["执行测试步骤"]
        RUN --> DISARM["watchdog.disarm()"]
        DISARM --> END["测试结束"]
    end

    subgraph WATCHDOG["Watchdog 6 路监控"]
        M1["M1 ConsoleMonitor<br/>控制台错误监听"]
        M2["M2 ProcessMonitor<br/>进程心跳检测"]
        M3["M3 TimeoutWatchdog<br/>操作超时监控"]
        M4["M4 DOMMonitor<br/>DOM 异常检测"]
        M5["M5 LogKeywordMonitor<br/>危险关键字匹配"]
        M6["M6 BehaviorMonitor<br/>行为指纹比对"]
    end

    subgraph TERMINATION["3 级终止"]
        LV1["Level 1: CRITICAL<br/>立即终止测试"]
        LV2["Level 2: ERROR<br/>截图后终止"]
        LV3["Level 3: WARN<br/>记录告警"]
    end

    ARM -->|"启动所有 Monitor"| WATCHDOG
    WATCHDOG -->|"每 500ms 轮询"| TERMINATION
    TERMINATION -->|"终止回调"| RUN
```

### 设计目标

| 目标 | 说明 |
|------|------|
| 实时性 | 500ms 心跳周期，异常发现后立即响应 |
| 全覆盖 | 6 路监控覆盖不同维度的异常信号 |
| 非侵入 | 监控器与被监控页面解耦，不修改应用代码 |
| 确定性 | 3 级终止机制确保异常被正确处理 |
| 可组合 | 每个 Monitor 可独立启用/禁用/扩展 |

## 核心架构

### Watchdog 调度器

```typescript
// frontend/e2e/watchdog/Watchdog.ts

export class Watchdog {
  private monitors: BaseMonitor[] = [];
  private terminated = false;
  private degradationAlerts: TerminateReason[] = [];
  private heartbeat: ReturnType<typeof setInterval> | null = null;
  private onTerminateCallback: ((reason: TerminateReason) => void) | null = null;

  constructor(private page: Page) {}

  async arm() {
    // 创建 6 路 Monitor 实例
    this.monitors = [
      new ConsoleMonitor(this.page),
      new ProcessMonitor(this.page),
      new TimeoutWatchdog(this.page),
      new DOMMonitor(),
      new LogKeywordMonitor(),
      new BehaviorMonitor(),
    ];
    for (const m of this.monitors) {
      await m.start(this.page);
    }
    // 500ms 心跳轮询
    this.heartbeat = setInterval(() => this.tick(), 500);
  }

  async disarm() {
    if (this.heartbeat) clearInterval(this.heartbeat);
    for (const m of this.monitors) {
      await m.stop();
    }
  }

  private async tick() {
    for (const m of this.monitors) {
      if (m.isTriggered()) {
        await this.terminate(m.getReason());
        return;
      }
    }
  }

  // 降级检测 API（供测试用例调用）
  async expectSliderUpdatesPreview(...) { ... }
  async expectNoConsoleErrors() { ... }
}
```

### BaseMonitor 抽象

所有 Monitor 继承自 `BaseMonitor` 抽象类，保证统一的接口契约：

```typescript
export abstract class BaseMonitor {
  protected triggered = false;
  protected reason: TerminateReason | null = null;

  abstract start(page: Page): Promise<void>;
  abstract stop(): Promise<void>;

  isTriggered(): boolean { return this.triggered; }

  getReason(): TerminateReason {
    if (!this.reason) throw new Error('Monitor triggered but no reason set');
    return this.reason;
  }

  protected trigger(reason: TerminateReason) {
    this.triggered = true;
    this.reason = reason;
  }
}
```

### TerminateReason

```typescript
export interface TerminateReason {
  monitor: string;           // 触发监听的标识（M1-M6）
  level: 'CRITICAL' | 'ERROR' | 'TIMEOUT' | 'ANOMALY' | 'WARN';
  type?: string;             // 可选类型标签
  message: string;           // 人类可读的描述
  context?: Record<string, unknown>; // 可选的上下文数据
}
```

## 6 路监控器

### M1: ConsoleMonitor（控制台监控）

ConsoleMonitor 监听浏览器控制台的所有输出，对 `console.error`、未捕获异常和页面崩溃做出即时反应。

```typescript
export class ConsoleMonitor extends BaseMonitor {
  async start(page: Page) {
    // 监听 console 调用
    page.on('console', (msg) => {
      if (msg.type() === 'error') {
        this.trigger({
          monitor: 'M1', level: 'ERROR',
          message: `console.error: ${msg.text()}`,
          context: { stack: msg.stack() },
        });
      }
    });

    // 监听未捕获的 JS 异常
    page.on('pageerror', (err) => {
      this.trigger({
        monitor: 'M1', level: 'ERROR',
        message: `Uncaught exception: ${err.message}`,
        context: { stack: err.stack },
      });
    });

    // 监听页面崩溃
    page.on('crash', () => {
      this.trigger({
        monitor: 'M2', level: 'CRITICAL',
        message: 'Page crashed!',
      });
    });
  }
}
```

**检测内容**：
- `console.error()` 调用 → ERROR 级别
- 未捕获的 JavaScript 异常 → ERROR 级别
- WebView 崩溃 → CRITICAL 级别
- `console.warn()` 调用 → 记录到缓冲区供后续分析（不触发终止）

**设计要点**：ConsoleMonitor 维持一个 500 条记录的循环缓冲区，测试用例可以通过 `ConsoleMonitor.getBuffer()` 获取完整日志用于调试。

### M2: ProcessMonitor（进程监控）

ProcessMonitor 通过定期发送心跳检测来确认 WebView 进程是否仍然响应。

```typescript
export class ProcessMonitor extends BaseMonitor {
  private checkInterval: ReturnType<typeof setInterval> | null = null;

  async start(page: Page) {
    this.checkInterval = setInterval(async () => {
      try {
        // 发送简单 evaluate 检测连接
        await page.evaluate(() => true);
      } catch {
        // 连接丢失，页面无响应
        this.trigger({
          monitor: 'M2', level: 'CRITICAL',
          message: 'WebDriver connection lost - page unresponsive',
        });
      }
    }, 2000); // 每隔 2 秒检测一次
  }

  async stop() {
    if (this.checkInterval) clearInterval(this.checkInterval);
  }
}
```

**检测内容**：
- WebDriver 连接中断 → CRITICAL 级别
- WebView 进程挂起 → 2 秒内发现并终止

### M3: TimeoutWatchdog（超时监控）

Timewatchdog 允许测试用例命名和跟踪长时间运行的操作，为每个操作设置独立的超时时间。

```typescript
export class TimeoutWatchdog extends BaseMonitor {
  private timers: Map<string, Timer> = new Map();
  private tickInterval: ReturnType<typeof setInterval> | null = null;

  async start(_page: Page) {
    this.tickInterval = setInterval(() => {
      const now = Date.now();
      for (const [name, timer] of this.timers) {
        if (now - timer.start > timer.timeout) {
          this.trigger({
            monitor: 'M3', level: 'TIMEOUT',
            message: `Step "${name}" timed out after ${timer.timeout}ms`,
          });
          this.timers.delete(name);
          return;
        }
      }
    }, 500);
  }

  startStep(name: string, timeoutMs = 15_000) {
    this.timers.set(name, { start: Date.now(), timeout: timeoutMs });
  }

  endStep(name: string) {
    this.timers.delete(name);
  }
}
```

**使用场景**：
- DAG 求值等待（超时 30s）
- 批处理执行完成（超时 120s）
- 图像解码（超时 10s）

### M4: DOMMonitor（DOM 异常监控）

DOMMonitor 在页面中注入 MutationObserver，实时监听 DOM 变化并检测异常模式。

```typescript
export class DOMMonitor extends BaseMonitor {
  async start(page: Page) {
    // 注入 MutationObserver 到页面
    await page.evaluate(() => {
      const observer = new MutationObserver((mutations) => {
        for (const mutation of mutations) {
          for (const node of mutation.addedNodes) {
            if (node instanceof HTMLElement) {
              // 检测 React Error Boundary
              if (node.hasAttribute('data-error-boundary')) {
                window.dispatchEvent(new CustomEvent('__watchdog_alert', {
                  detail: { type: 'DOM_ERROR_BOUNDARY', message: 'Error Boundary 出现' },
                }));
              }
              // 检测意外弹窗
              if (node.getAttribute('role') === 'alertdialog'
                  && !node.hasAttribute('data-expected')) {
                window.dispatchEvent(new CustomEvent('__watchdog_alert', {
                  detail: { type: 'DOM_UNEXPECTED_DIALOG', message: '意外弹窗' },
                }));
              }
              // 检测错误提示元素
              if (node.matches?.('.error-message, [data-error], .fluent-error')) {
                window.dispatchEvent(new CustomEvent('__watchdog_alert', {
                  detail: { type: 'DOM_ERROR_VISIBLE', message: 'DOM 中出现错误元素' },
                }));
              }
            }
          }
        }
      });
      observer.observe(document.body, { childList: true, subtree: true });
    });
  }
}
```

**检测内容**：
- React Error Boundary 被触发 → WARN 级别
- 意外弹窗（未标记 `data-expected`）→ WARN 级别
- 错误提示元素（`.error-message`, `[data-error]`）→ WARN 级别

### M5: LogKeywordMonitor（关键字监控）

LogKeywordMonitor 在控制台日志中匹配预定义的危险关键字，覆盖 Rust 端和 JS 端的错误信号。

```typescript
const DEFAULT_RULES: KeywordRule[] = [
  { pattern: /\bpanic\b/i,         level: 'CRITICAL', label: 'Rust panic' },
  { pattern: /\bunreachable\b/i,   level: 'CRITICAL', label: 'Unreachable code' },
  { pattern: /\babort\b/i,         level: 'CRITICAL', label: 'Abort' },
  { pattern: /\bOOM\b|\bout of memory\b/i, level: 'CRITICAL', label: 'Out of memory' },
  { pattern: /\binvoke failed\b/i, level: 'ERROR',    label: 'Invoke failed' },
  { pattern: /\btimed out\b/i,     level: 'TIMEOUT',  label: 'Operation timeout' },
  { pattern: /\bpermission denied\b/i, level: 'ERROR', label: 'Permission denied' },
];
```

**匹配规则**（可扩展）：
- `panic`、`unreachable`、`abort` → CRITICAL（Rust 级致命错误）
- `OOM`、`out of memory` → CRITICAL（内存耗尽）
- `invoke failed` → ERROR（Tauri IPC 失败）
- `timed out` → TIMEOUT（操作超时）
- `permission denied` → ERROR（权限拒绝）

### M6: BehaviorMonitor（行为监控）

BehaviorMonitor 是 Watchdog 中最复杂的监控器，通过 DOM 指纹比对和行为语义分析检测静默降级。

```typescript
export class BehaviorMonitor extends BaseMonitor {
  // 规则 1: 操作后 UI 无变化（DOM 指纹比对）
  async expectResponsive(page: Page, operation: () => Promise<void>, label: string) {
    const before = await this.captureSnapshot(page);
    await operation();
    const after = await this.captureSnapshot(page);

    if (before.digest === after.digest) {
      this.trigger({
        monitor: 'M6', level: 'ANOMALY',
        type: '🛑 DEGRADATION',
        message: `"${label}" 没有产生 UI 变化——可能静默降级`,
        context: { before, after },
      });
    }
  }

  // 规则 2: 状态切换无效
  async expectStateTransition(
    page: Page, action: () => Promise<void>,
    stateCheck: () => Promise<boolean>, label: string,
  ) {
    const before = await stateCheck();
    await action();
    const after = await stateCheck();
    if (before === after) {
      this.trigger({
        monitor: 'M6', level: 'ANOMALY',
        type: '🛑 DEGRADATION',
        message: `"${label}" 状态没有变化`,
      });
    }
  }

  // 规则 3: 元素交互无响应
  async expectElementResponds(
    page: Page, selector: string, action: string, attribute: string,
  ) {
    const before = await page.evaluate(...);
    await page.click(selector);
    const after = await page.evaluate(...);
    if (before === after) {
      this.trigger({ ... });
    }
  }

  // 捕获 DOM 快照
  private async captureSnapshot(page: Page): Promise<StateSnapshot> {
    return page.evaluate(() => ({
      digest: hash(document.body?.innerHTML || ''),
      visibleCount: document.querySelectorAll('*:not([hidden])').length,
      interactiveCount: document.querySelectorAll('button, input, select').length,
      mode: document.querySelector('[data-testid="status-mode"]')?.textContent || null,
    }));
  }
}
```

**检测内容**：
- 操作后 DOM 指纹无变化 → ANOMALY（可能是降级）
- 状态切换（如多选/单选）无效 → ANOMALY
- 点击元素后属性无变化 → ANOMALY

## 3 级终止机制

Watchdog 根据异常严重程度采用 3 级终止策略：

```mermaid
flowchart TB
    TRIGGER["Monitor 触发"] --> CHECK_LEVEL{判断级别}

    CHECK_LEVEL -->|"CRITICAL"| LV1["Level 1: 立即终止<br/>panic / abort / OOM<br/>页面崩溃 / 连接丢失"]
    CHECK_LEVEL -->|"ERROR / TIMEOUT"| LV2["Level 2: 截图后终止<br/>console.error / invoke failed<br/>超时 / 未捕获异常"]
    CHECK_LEVEL -->|"WARN / ANOMALY"| LV3["Level 3: 记录告警<br/>Error Boundary / 意外弹窗<br/>行为指纹异常"]

    LV1 --> REPORT["报告到 Watchdog 面板"]
    LV2 --> SCREENSHOT["自动截图"] --> REPORT
    LV3 --> RECORD["记录到 degradationAlerts"] --> CONTINUE["测试继续执行<br/>但最终标记为警告"]
```

| 级别 | 触发条件 | 行为 | 示例 |
|------|---------|------|------|
| **CRITICAL** | 致命错误 | 立即终止测试 | Rust panic、页面崩溃、OOM、连接丢失 |
| **ERROR** | 严重错误 | 截图后终止测试 | console.error、未捕获异常、invoke 失败 |
| **TIMEOUT** | 超时 | 截图后终止测试 | 操作超过 15s、批处理超过 120s |
| **WARN** | 警告 | 记录告警，继续执行 | Error Boundary 触发、意外弹窗 |
| **ANOMALY** | 异常行为 | 记录降级告警，继续执行 | DOM 指纹无变化、状态切换无效 |

## Watchdog 与测试用例的关系

Watchdog 在每个测试用例中的生命周期：

```typescript
test('滑块必须更新预览', async ({ page, watchdog }) => {
    // watchdog.arm() 已在 Fixture 中调用

    await page.goto('/');
    await page.setInputFiles('[data-testid="file-input"]', '...');
    await page.click('[data-testid="image-card-0"]');
    await page.click('[data-testid="open-plugin-browser"]');
    await page.dragAndDrop('[data-testid="plugin-card-exposure"]', '[data-testid="dag-canvas"]');
    await page.click('[data-testid="dag-node"]');

    // 显式调用降级检测 API
    const updated = await watchdog.expectSliderUpdatesPreview(
        '[data-testid="param-slider-exposure"]',
        '[data-testid="preview-img"]',
        '1.5'
    );
    expect(updated).toBe(true);

    // watchdog.disarm() 已在 Fixture 中调用
});
```

在测试执行过程中，Watchdog 是**始终在线**的——即使测试用例没有显式调用 Watchdog API，M1-M5 五个监控器也在后台自动运行。

## 降级检测 API

Watchdog 为测试用例提供显式的降级检测 API：

```typescript
// 检查预览是否已更新（基于 data-hash 属性变化）
async expectPreviewUpdated(selector: string): Promise<boolean>

// 检查是否有 console.error（由 M1 实时检测）
async expectNoConsoleErrors(): Promise<boolean>

// 检查滑动参数后预览是否更新（降级检测核心）
async expectSliderUpdatesPreview(
    sliderSelector: string,
    previewSelector: string,
    value: string
): Promise<boolean>
```

## 扩展机制

Watchdog 的 Monitor 是可扩展的。新监控器只需继承 `BaseMonitor` 并实现 `start()`/`stop()` 方法：

```typescript
// 示例：添加网络请求监控器
export class NetworkMonitor extends BaseMonitor {
  async start(page: Page) {
    page.on('requestfailed', (request) => {
      this.trigger({
        monitor: 'M7', level: 'ERROR',
        message: `Network request failed: ${request.url()}`,
        context: { failure: request.failure()?.errorText },
      });
    });
  }

  async stop() { /* 无需清理 */ }
}
```

然后将新 Monitor 添加到 `Watchdog.arm()` 的列表中即可。

## 日志与调试

Watchdog 为每个触发的异常提供丰富的调试信息：

```
🚨 WATCHDOG: [M1] ERROR — console.error: Failed to load schema for Exposure
  context: { stack: "Error: ... at loadSchema (schema.ts:42)" }

🚨 WATCHDOG: [M3] TIMEOUT — Step "batch-process" timed out after 120000ms

🚨 WATCHDOG: [M6] ANOMALY — 🛑 DEGRADATION "Slider changed to 1.5 but preview did NOT update"
  context: {
    before: { digest: "a1b2c3", visibleCount: 42, interactiveCount: 15 },
    after:  { digest: "a1b2c3", visibleCount: 42, interactiveCount: 15 }
  }
```

---

*"降级即错误"是 imgcore 测试的硬性原则。任何静默降级都被视为严重缺陷。*
