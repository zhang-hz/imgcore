# 降级检测

> 本文档定义 imgcore 的降级检测体系——12 条降级规则、133 个检测点以及"降级即错误"原则的完整阐释。这是 imgcore 测试哲学的最高准则。

## 核心理念："降级即错误"

"降级即错误"（Degradation Is A Bug, DIAB）是 imgcore 测试体系中最根本的原则。这一原则的定义如下：

> **降级**是指系统在遇到非致命错误时，选择静默忽略、降级处理或用不正确的默认值替代，而非向用户明确报告问题的行为。

### 为什么要禁止降级？

在传统图像处理软件中，降级行为非常普遍：

```
传统软件中的降级行为：
  1. 无法解码 RAW 文件 → 静默跳过，不通知用户 ✓（被认为可接受）
  2. 参数超出有效范围 → 回退到默认值，不提示 ✓
  3. 算子执行失败 → 输出未处理的原始图像 ✓
  4. 插件加载失败 → 不加载，不报告 ✓
```

在 imgcore 中，上述行为全部被视为**严重缺陷**。

```mermaid
flowchart TB
    subgraph NORMAL["正常路径"]
        INPUT["用户操作"] --> PROCESS["系统处理"] --> OUTPUT["正确输出"]
    end

    subgraph DEGRADE["降级路径（被禁止）"]
        ERROR["系统遇到错误"] --> SILENT["静默降级"]
        SILENT --> WRONG["不正确/空输出"]
        SILENT --> USER["用户不知情"]
    end

    subgraph CORRECT["正确路径（必须）"]
        ERROR2["系统遇到错误"] --> REPORT["明确报告错误"]
        REPORT --> FEEDBACK["用户看到错误提示"]
        REPORT --> RETRY["提供重试/恢复选项"]
    end

    NORMAL -->|"无错误"| OK["测试通过"]
    ERROR -->|"错误处理"| CORRECT
    ERROR -->|"❌ 被禁止"| DEGRADE
    CORRECT --> OK
    DEGRADE --> FAIL["测试失败"]
```

### 原则的适用范围

"降级即错误"原则贯穿整个测试体系，覆盖面包括：

| 层次 | 降级行为 | 正确行为 |
|------|---------|---------|
| 前端 UI | 参数越界回退默认值 | 显示有效性提示 |
| 前端 UI | Schema 加载失败显示空白 | 显示错误面板 + 重试按钮 |
| 前端 UI | IPC invoke 失败静默跳过 | 显示错误 Toast |
| 前端 UI | 不支持的格式静默忽略 | 显示"不支持"错误 Toast |
| DAG 引擎 | 循环连接时静默忽略 | 检测循环并显示警告 |
| DAG 引擎 | 未连接节点静默跳过 | 显示未连接警告 |
| DAG 引擎 | 节点执行失败返回默认图像 | 返回明确的 Err |
| DAG 引擎 | 空图求值无输出 | 返回明确的错误 |
| 算子 | 参数越界 clamp 而不通知 | 参数验证失败返回错误 |
| IO 层 | 文件解码失败返回空图像 | 返回明确的解码错误 |
| IO 层 | 不支持的格式静默跳过 | 注册表验证失败返回错误 |
| 插件系统 | 插件加载失败静默跳过 | 报告加载错误详情 |

## 12 条降级规则

imgcore 定义了 12 条具体的降级检测规则（R1-R12），覆盖前端、后端和通信层。

### R1: 参数变化必须更新预览

当用户调节任何参数滑块/数值输入时，预览图像必须在合理时间内更新。

**检测点**：
- SliderValueChange → Preview data-hash 变化
- NumberInput → Preview data-hash 变化
- BoolToggle → Preview data-hash 变化
- EnumSelect → Preview data-hash 变化
- ColorPicker → Preview data-hash 变化
- CurveEditor → Preview data-hash 变化

**覆盖位置**：6 个检测点

```mermaid
sequenceDiagram
    participant User as 用户
    participant UI as 参数面板
    participant Backend as 后端引擎
    participant Preview as 预览组件

    User->>UI: 拖动曝光滑块到 +1.5
    UI->>Backend: invoke("read_file", {params})
    Backend->>Backend: DAG 重新求值
    Backend-->>Preview: AppEvent::PreviewUpdated
    Preview->>Preview: data-hash 更新
    
    Note over Preview: Watchdog 检测<br/>data-hash 变化
    Note over UI,Preview: 如果 data-hash 没变<br/>→ 🛑 R1 降级
```

### R2: 不允许未处理的 console.error

任何 JavaScript 运行时错误或显式 `console.error` 调用都被视为异常。

**检测点**：
- console.error() 调用
- 未捕获的异常（pageerror）
- Promise 未处理的 rejection
- React 渲染错误

**覆盖位置**：4 个检测点

### R3: 错误必须展示错误面板（不能是空白）

当后端操作失败时，前端必须展示有意义的错误 UI，而不是保持空白或恢复到之前的状态。

**检测点**：
- Schema 加载失败 → `.schema-error` 可见，`.retry-button` 可见
- IPC invoke 失败 → `.error-toast` 可见，包含错误描述
- 不支持的格式 → `.error-toast` 可见，包含 "不支持"
- DAG 循环检测 → `.pipeline-error` 可见，包含 "循环"
- 插件加载失败 → `.plugin-error` 可见，包含加载错误详情

**覆盖位置**：8 个检测点

### R4: Override 隔离性

图片的 Override 设置不能泄漏到其他图片。四级覆盖系统（Pin/Instance/Library/Global）必须严格遵守隔离规则。

**检测点**：
- 图片 A 设置 Override → 切换到图片 B → B 不应显示 A 的 Override
- 图片 A 设置 Override → 批量处理图片 B → B 不应应用 A 的 Override
- 删除图片 A → 撤销 → 其他图片的 Override 不变

**覆盖位置**：6 个检测点

### R5: DAG 连接完整性

DAG 中的节点连接状态必须被正确追踪和报告。

**检测点**：
- 未连接节点 → `.disconnected-warning` 可见
- 循环连接 → `.pipeline-error` 可见，包含 "循环"
- 无效连接（输出→输出）→ 连接被拒绝
- 断开的边（节点被删除）→ 边自动移除
- 孤立节点（无入边也无出边）→ 警告但允许

**覆盖位置**：10 个检测点

### R6: 参数重置必须恢复到默认值

用户点击"重置"按钮后，所有参数必须恢复到算子定义的默认值。

**检测点**：
- 单个参数重置 → 返回默认值
- 全部参数重置 → 所有参数返回默认值
- 重置后撤销 → 恢复到之前的值
- Override 参数重置 → Override 被清除

**覆盖位置**：8 个检测点

### R7: UI 响应性

在执行耗时操作（批处理、大图解码、批量缩略图）期间，UI 必须保持响应。

**检测点**：
- 批处理时 → 进度条更新，取消按钮可用
- 大图解码时 → 进度指示器可见
- 批量缩略图生成时 → 逐个显示而非一次性全部出现

**覆盖位置**：6 个检测点

### R8: 模块级降级禁止

各 Rust crate 的核心函数不能降级——即遇到错误必须返回 Err，不能返回默认值。

**检测点**：

```rust
// imgcore-buffer
- ImageF32::new(0, 10, 4, ...) → Err       ✅
- ImageF32::new(10, 10, 5, ...) → Err       ✅
- IccProfile::empty().serialize() → Err     ✅

// imgcore-dag
- connect(b, 0, a, 0) 循环 → Err           ✅
- 空图 evaluate → Err                       ✅
- 引用不存在节点 → Err                       ✅

// imgcore-io
- 不支持格式的 decode → Err                  ✅
- 损坏文件的 decode → Err                    ✅
- read_file 不存在路径 → Err                 ✅

// imgcore-ops
- Exposure::new(inf) → Err                   ✅
- ToneCurve::new(空点集) → Err               ✅
- Crop::new(w=0, h=0) → Err                  ✅
```

**覆盖位置**：30 个检测点

### R9: 前端 Store 状态一致性

Zustand Store 的状态变更必须保持一致性——不能出现不一致的组合状态。

**检测点**：
- `mode` 必须是 `'edit' | 'batch'`，不能是 undefined/null
- `selectedIds` 中的 ID 必须存在于 `library` 中
- `activeFileId` 为 null 时预览组件渲染空状态
- `undoStack` 空时 `undo()` 不执行操作
- `redoStack` 空时 `redo()` 不执行操作
- 批处理 `state` 转换必须合法（queued → running → done/cancelled）

**覆盖位置**：20 个检测点

### R10: 序列化/反序列化一致性

所有跨进程传输的数据类型必须保证序列化/反序列化一致性。

**检测点**：
- WidgetKind 13 种变体的 JSON roundtrip
- ColorSpaceTag 8 种值的字符串 roundtrip
- AppState 的 JSON roundtrip
- Settings 的 JSON roundtrip
- Preset 的 JSON roundtrip
- BatchProgress 的 JSON roundtrip

**覆盖位置**：12 个检测点

### R11: 并发安全性

多线程/多协程并发操作不能导致数据竞争、死锁或状态不一致。

**检测点**：
- 多个线程同时读/写 AppState → 无 panic
- 多个线程同时评估 DAG → 结果正确
- 批处理中取消操作 → 正确终止不残留
- 缩略图生成并发 → 缓存不损坏
- 多个 Tauri 命令同时到达 → 正确序列化

**覆盖位置**：15 个检测点

### R12: 资源泄漏防护

系统资源（内存、文件句柄、线程）必须在操作完成后正确释放。

**检测点**：
- 大图像操作后内存被回收
- 文件读取后句柄被关闭
- 插件卸载后动态库被释放
- 取消批处理后临时文件被清理
- 关闭应用后所有后台线程终止

**覆盖位置**：8 个检测点

## 133 个检测点分布

```mermaid
flowchart TB
    subgraph TOTAL["133 个降级检测点"]
        R1["R1: 参数→预览更新<br/>6 个"]
        R2["R2: 无 console.error<br/>4 个"]
        R3["R3: 错误面板展示<br/>8 个"]
        R4["R4: Override 隔离<br/>6 个"]
        R5["R5: DAG 完整性<br/>10 个"]
        R6["R6: 参数重置<br/>8 个"]
        R7["R7: UI 响应性<br/>6 个"]
        R8["R8: 模块级降级<br/>30 个"]
        R9["R9: Store 一致性<br/>20 个"]
        R10["R10: 序列化 roundtrip<br/>12 个"]
        R11["R11: 并发安全<br/>15 个"]
        R12["R12: 资源泄漏<br/>8 个"]
    end
```

按检测方式分类：

```mermaid
flowchart LR
    subgraph STATIC["静态检测（40 个）"]
        COMPILE["编译期检查<br/>类型系统、Trait bound"]
        CLIPPY["Clippy lint<br/>代码规范"]
    end

    subgraph UNIT["单元测试检测（48 个）"]
        RUST["Rust 测试<br/>R8/R10/R11"]
        TS["TypeScript 测试<br/>R9/R10"]
    end

    subgraph WATCHDOG["Watchdog 实时检测（30 个）"]
        M1["M1 ConsoleMonitor<br/>R2"]
        M4["M4 DOMMonitor<br/>R3/R7"]
        M5["M5 LogKeywordMonitor<br/>R11"]
        M6["M6 BehaviorMonitor<br/>R1/R4/R5/R6"]
    end

    subgraph E2E["E2E 显式验证（15 个）"]
        SPEC["测试用例断言<br/>R1/R3/R4/R5/R6/R7"]
    end

    STATIC -->|"CI 门禁"| PASS["通过/失败"]
    UNIT -->|"cargo test + vitest"| PASS
    WATCHDOG -->|"实时检测"| PASS
    E2E -->|"显式验证"| PASS
```

| 检测方式 | 检测点数量 | 覆盖规则 | 检测时机 |
|---------|-----------|---------|---------|
| 编译期检查 | 40 | R8, R10 | 编译时 |
| Rust 单元测试 | 30 | R8, R10, R11 | CI `cargo test` |
| TypeScript 测试 | 18 | R9, R10 | CI `vitest run` |
| Watchdog M1-M5 | 16 | R2, R3, R7, R11 | E2E 执行期间 |
| Watchdog M6 | 14 | R1, R4, R5, R6 | E2E 执行期间 |
| E2E 显式验证 | 15 | R1, R3, R4, R5, R6, R7 | E2E 断言 |

## 检测点在代码中的体现

### 前端：data-testid 属性

降级检测点在前端通过 `data-testid` 和 `data-hash` 属性暴露给测试框架：

```tsx
// 参数面板：降级检测属性
<SliderWidget
  label="曝光"
  value={exposure}
  data-testid="param-slider-exposure"
  onChange={handleChange}
/>

// 预览组件：data-hash 用于检测更新
<PreviewView
  data-testid="preview-img"
  data-hash={computeHash(currentOutput)}
  data-state={previewState}  // "before" | "after" | "bypassed"
/>

// 错误面板
<div
  data-testid="schema-error"
  class="error-message"
>
  加载 Schema 失败: {errorMessage}
  <button data-testid="retry-button">重试</button>
</div>
```

### 后端：Result 类型

后端通过 Rust 的 `Result<T, E>` 类型强制实现降级禁止——函数要么返回正确结果，要么返回明确错误：

```rust
// ✅ 正确：返回 Result，错误路径提供信息
pub fn decode(path: &Path) -> Result<SharedImage, IoError> {
    let format = registry.detect_format(path)?;  // 传播错误
    let decoder = format.create_decoder()?;      // 传播错误
    decoder.decode(path)                          // 传播错误
}

// ❌ 降级（被禁止）：静默返回默认值
pub fn decode(path: &Path) -> SharedImage {
    match registry.detect_format(path) {
        Ok(format) => { /* ... */ },
        Err(_) => return SharedImage::default(),  // ❌ 降级！
    }
}
```

### Watchdog：降级检测 API

```typescript
// Watchdog 降级检测方法
// R1: 滑块变化→预览更新
async expectSliderUpdatesPreview(
    sliderSelector: string,
    previewSelector: string,
    value: string
): Promise<boolean> {
    const beforeHash = await getHash(previewSelector);
    await page.fill(sliderSelector, value);
    try {
        await waitForHashChange(previewSelector, beforeHash);
        return true;
    } catch {
        await this.terminate({
            monitor: 'M6', level: 'ANOMALY',
            type: '🛑 DEGRADATION',
            message: `滑块改为${value}，预览未更新`,
        });
        return false;
    }
}
```

## 降级检测在 CI 中的行为

```mermaid
flowchart TB
    START["CI 触发 E2E 测试"] --> RUN["执行测试用例"]
    RUN --> MONITOR["Watchdog 6 路监控"]
    
    MONITOR --> CHECK{检测到降级？}
    
    CHECK -->|"无降级"| PASS["测试通过 ✅"]
    CHECK -->|"CRITICAL 降级"| FAIL_CRIT["❌ 测试失败<br/>Rust panic / OOM<br/>CRITICAL: 立即失败"]
    CHECK -->|"ANOMALY 降级"| FAIL_ANOM["❌ 测试失败<br/>参数→预览未更新<br/>Override 泄漏<br/>ANOMALY: 降级标记"]
    CHECK -->|"WARN 降级"| WARN["⚠️ 测试通过但标记警告<br/>Error Boundary 出现<br/>WARN: 记录日志"]

    FAIL_CRIT --> REPORT["报告到 CI 面板"]
    FAIL_ANOM --> REPORT
    WARN --> REPORT
    
    subgraph CI_PANEL["CI 面板展示"]
        R1_1["🛑 R1: 参数变化未更新预览 ✗"]
        R2_1["R2: console.error ✗"]
        R3_1["R3: 错误面板显示 ✓"]
    end
```

CI 对降级检测失败的处理：

```
E2E Test Results:
  ✅ A1: App lifecycle .......................... 4/4 passed
  ✅ A2-A4: File & Filmstrip .................. 8/8 passed
  ❌ A5: Pipeline Editor ...................... 3/5 passed
       - "select node shows parameter panel"  ✅
       - "drag plugin to DAG canvas"         ✅
       - "connect two nodes creates edge"    ✅
       - 🛑 **DEGRADATION R1**: "slider change" — preview did not update
       - 🛑 **DEGRADATION R5**: "disconnected node" — no warning shown
  ✅ B1-B4: Batch ............................. 6/6 passed
  ⚠️  Z1: Degradation ......................... 5/8 passed
       - 3 degradation warnings logged
```

## 降级严重性分级

| 严重性 | 规则 | 描述 | CI 行为 |
|--------|------|------|---------|
| **P0** | R8 | 模块级降级（函数返回默认值而非 Err） | 立即失败 |
| **P0** | R11 | 并发安全（数据竞争/死锁） | 立即失败 |
| **P0** | R12 | 资源泄漏（OOM/句柄泄漏） | 立即失败 |
| **P1** | R1 | 参数变化未更新预览 | 降级失败 |
| **P1** | R3 | 错误未显示面板 | 降级失败 |
| **P1** | R5 | DAG 完整性未验证 | 降级失败 |
| **P2** | R2 | console.error 未处理 | 降级失败 |
| **P2** | R4 | Override 泄漏 | 降级失败 |
| **P2** | R6 | 参数重置不正确 | 降级失败 |
| **P3** | R7 | UI 响应性不足 | 警告 |
| **P3** | R9 | Store 状态不一致 | 警告 |
| **P3** | R10 | 序列化不一致 | 警告 |

## 降级检测的实际效果

降级检测体系在实际运行中能够捕获的传统测试难以发现的问题：

| 实际场景 | 传统测试是否会捕获 | imgcore 是否会捕获 |
|---------|-----------------|-------------------|
| 滑块拖动后预览卡住未更新 | ❌（测试通过因为未崩溃） | ✅ R1 触发 |
| Schema 加载失败显示空白面板 | ❌（测试通过因为未崩溃） | ✅ R3 触发 |
| Override 泄漏到其他图片 | ❌（测试通过因为无报错） | ✅ R4 触发 |
| 未连接节点静默跳过 | ❌（测试通过因为求值成功） | ✅ R5 触发 |
| 函数返回默认值而非错误 | ❌（测试通过因为返回非空） | ✅ R8 触发 |
| 并发写入导致数据不一致 | ❌（偶发，难以稳定复现） | ✅ R11 触发 |
| 内存泄漏导致 OOM | ❌（短时测试不表现） | ✅ R12 触发 |

## 降级检测的持续集成

降级检测不是一次性的工作——它需要在 CI 中持续运行并作为质量门禁：

```yaml
# CI 质量门禁：降级检测点通过率必须为 100%
degradation-check:
  runs-on: ubuntu-latest
  needs: e2e-tests
  steps:
    - name: Check degradation report
      run: |
        if grep -q "DEGRADATION" e2e-report/results.json; then
          echo "❌ Degradation detected! See e2e-report for details."
          exit 1
        fi
      shell: bash
```

---

*"降级即错误"是 imgcore 测试的硬性原则。任何静默降级都被视为严重缺陷。*
