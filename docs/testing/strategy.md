# 测试策略

> 本文档定义 imgcore 的全局测试策略，包括测试金字塔、核心理念、覆盖率目标和命名规范。所有测试活动遵循"降级即错误"的硬性原则。

## 核心理念

imgcore 的测试哲学建立在三条基石之上：

### 降级即错误

这是 imgcore 测试体系中**最核心**的原则。所谓"降级"（Degradation），是指系统在遇到非致命错误时选择静默忽略、降级处理而非明确报告的行为。在传统测试中，系统不崩溃即视为通过；但在 imgcore 中，任何形式的静默降级都被视为与崩溃同等严重的缺陷。

```
传统测试视角:
  崩溃 ❌ → 缺陷
  正确 ✅ → 通过
  静默降级 ⚠️ → 可接受（❌ 错误认知）

imgcore 测试视角:
  崩溃 ❌ → 缺陷
  正确 ✅ → 通过
  静默降级 ❌ → 缺陷（与崩溃同等严重）
```

这一理念贯穿整个测试体系：
- 前端 Widget 参数越界时必须显示错误提示，不允许回退到默认值
- 后端算子处理失败时必须返回 Err，不允许返回默认图像
- DAG 中存在未连接节点时必须显示警告，不允许静默跳过
- Schema 加载失败时必须显示错误面板，不允许显示空白

### 可测试性优先

每一行生产代码在编写时都必须考虑可测试性。具体体现在：

- **依赖注入**：所有外部依赖（文件系统、网络、计时器）均通过 trait 抽象，测试时注入 mock
- **纯函数核心**：业务逻辑尽可能提取为纯函数，不依赖全局状态
- **接口契约**：每个模块的公共 API 都定义了清晰的输入/输出/不变量/错误四元组
- **测试工具 crate**：`imgcore-test-utils` 提供测试专用的图像生成器（渐变图、彩条图、纯色图）和断言辅助函数

### 防御式测试

测试不仅要验证"正常路径是否工作"，更要验证"异常路径是否有明确的失败信号"。每条测试用例都覆盖一个具体的、可观测的契约——要么输出正确结果，要么抛出明确的错误，绝不允许悄无声息地失败。

## 测试金字塔

imgcore 采用经典的分层测试策略，从上到下依次为 E2E 测试、组件与属性测试、单元测试。每层的数量与执行速度成反比。

```mermaid
flowchart TB
    subgraph E2E["E2E 测试（GUI 级别）"]
        E2E_TESTS["42 个测试用例<br/>Playwright + tauri-driver<br/>覆盖完整用户流程"]
    end

    subgraph COMP["组件测试 + 属性测试"]
        COMP_TESTS["6 个测试套件<br/>React Testing Library<br/>proptest 随机验证"]
    end

    subgraph UNIT["单元测试（Rust + Frontend）"]
        UNIT_RUST["70+ Rust 测试<br/>15 个 crate × 每个 crate 5+ 测试<br/>cargo test"]
        UNIT_TS["20+ TypeScript 测试<br/>Vitest + jsdom<br/>Store、Widget、工具函数"]
    end

    subgraph STATIC["静态分析 + 类型检查"]
        CLIPPY["cargo clippy<br/>严格 lint 配置"]
        TS_CHECK["tsc --noEmit<br/>TypeScript 严格模式"]
        RUST_ANALYZER["rust-analyzer<br/>IDE 实时检查"]
    end

    STATIC --> UNIT_TS
    STATIC --> UNIT_RUST
    UNIT_RUST --> COMP_TESTS
    UNIT_TS --> COMP_TESTS
    COMP_TESTS --> E2E_TESTS
```

### 各层职责

| 层 | 技术栈 | 数量 | 运行时间 | 覆盖目标 |
|---|--------|------|---------|---------|
| 静态分析 | clippy + tsc | N/A | < 1 min | 类型安全、代码规范 |
| 单元测试 | cargo test + Vitest | 90+ | < 2 min | 模块级逻辑正确性 |
| 属性测试 | proptest | 4 个套件 | < 1 min | 随机输入的不变量 |
| 组件测试 | React Testing Library | 6 个套件 | < 30 s | UI 组件渲染与交互 |
| E2E 测试 | Playwright + tauri-driver | 42 | < 5 min | 完整用户流程 |

### 测试运行命令

```bash
# Rust 单元测试 + 属性测试
cargo test

# Rust 测试（含 E2E 集成测试）
cargo test -- --include-ignored

# 前端 Vitest 单元测试
cd frontend && npx vitest run

# 前端 Vitest 带覆盖率报告
cd frontend && npx vitest run --coverage

# E2E 测试
cd frontend && npx playwright test

# 全部测试
make test                          # Makefile.toml: cargo test + vitest run
make test-e2e                      # Makefile.toml: playwright test
make test-all                      # Makefile.toml: cargo test + vitest + playwright
```

## 覆盖率目标

imgcore 设定明确的代码覆盖率目标，作为 CI 流水线的质量门禁：

| 指标 | 当前目标 | 硬性门禁 | 测量工具 |
|------|---------|---------|---------|
| Rust 行覆盖率 | ≥ 80% | ≥ 70% | tarpaulin / llvm-cov |
| Rust 分支覆盖率 | ≥ 70% | ≥ 60% | tarpaulin / llvm-cov |
| TypeScript 行覆盖率 | ≥ 75% | ≥ 65% | Vitest --coverage |
| TypeScript 分支覆盖率 | ≥ 65% | ≥ 55% | Vitest --coverage |
| E2E 场景通过率 | 100% | 100% | Playwright |
| 降级检测点通过率 | 100% | 100% | Watchdog 日志 |

### Rust 覆盖率配置

```toml
# .github/workflows/ci.yml 中配置
[cargo-tarpaulin]
args = [
  "--skip-clean",
  "--out", "Xml",
  "--exclude-files", "**/tests/**",
  "--exclude-files", "**/benches/**",
  "--line-coverage", "80",
  "--branch-coverage", "70",
]
```

### TypeScript 覆盖率配置

```ts
// vitest.config.ts 中的 coverage 配置
test: {
  coverage: {
    provider: 'v8',
    reporter: ['text', 'lcov', 'html'],
    lines: 75,
    branches: 65,
    functions: 70,
    statements: 75,
    include: ['src/**/*.{ts,tsx}'],
    exclude: [
      'src/**/*.test.{ts,tsx}',
      'src/**/*.spec.{ts,tsx}',
      'src/vite-env.d.ts',
      'src/main.tsx',
    ],
  },
}
```

### 覆盖率豁免原则

以下情况允许豁免覆盖率要求，但必须在代码中以注释形式注明理由：

1. **死代码路径**：编译器要求但业务不会走到（如 `match` 的 `unreachable!` 分支）
2. **平台特定代码**：仅在其他平台运行的代码（如 Windows 专用 API）
3. **调试工具**：仅在 `debug` 模式下编译的辅助函数
4. **第三方绑定**：外部库的薄封装层

豁免格式：

```rust
// coverage:ignore 此分支仅在 Windows 平台触发
#[cfg(target_os = "windows")]
fn windows_specific() { ... }
```

```typescript
// coverage:ignore 此分支为 Vite 开发服务器专用
if (import.meta.env.DEV) { ... }
```

## 测试命名规范

### Rust 测试命名

```rust
// 单元测试: test_{module}_{scenario}
#[test]
fn test_graph_add_node() { ... }

#[test]
fn test_graph_cycle_detection() { ... }

// 集成测试: e2e_{category}_{scenario}
#[test]
fn e2e_gradient_has_expected_pixels() { ... }
```

### TypeScript 测试命名

```typescript
// describe 块: 组件/Store 名称
// it 块: 行为描述（中文优先）
describe('useAppStore', () => {
  it('应切换编辑/批处理模式', () => { ... });
  it('应添加和删除文件', () => { ... });
});
```

### E2E 测试命名

```
{分类}: {场景描述}

分类前缀:
A1-A9 — 功能测试（App、File、Filmstrip、Pipeline、Params 等）
B1-B4 — 批处理与导出
C1-C6 — 结果验证与错误处理
D1-D2 — 边缘情况
Z1 — 降级检测套件
```

```typescript
test.describe('A1: 应用生命周期与模式切换', () => {
  test('应用启动后显示空状态', async ({ page }) => { ... });
  test('可在编辑/批处理模式间切换', async ({ page }) => { ... });
});
```

## Watchdog 与降级检测体系

Watchdog 是 imgcore 测试体系中**区别于传统测试框架**的核心创新。它不是独立的测试层，而是嵌入在 E2E 测试运行过程中的 6 路并行监控器。

```mermaid
flowchart LR
    subgraph E2E["E2E 测试执行"]
        SPEC["测试用例"]
    end

    subgraph WATCHDOG["Watchdog 6 路监控"]
        M1["M1 ConsoleMonitor<br/>console.error 检测"]
        M2["M2 ProcessMonitor<br/>进程心跳检测"]
        M3["M3 TimeoutWatchdog<br/>操作超时检测"]
        M4["M4 DOMMonitor<br/>DOM 异常检测"]
        M5["M5 LogKeywordMonitor<br/>关键字匹配"]
        M6["M6 BehaviorMonitor<br/>行为指纹比对"]
    end

    subgraph TERM["三级终止机制"]
        CRIT["CRITICAL → 立即终止"]
        ERROR["ERROR → 截图后终止"]
        WARN["WARN → 记录告警"]
    end

    SPEC -->|"测试执行期间"| WATCHDOG
    WATCHDOG -->|"触发"| TERM
```

详见 [Watchdog 守护引擎](./watchdog) 与 [降级检测](./degradation) 章节。

## 测试数据管理

### 测试图像

E2E 测试使用的图像文件存放在 `frontend/e2e/fixtures/test-images/` 目录下：

| 文件 | 格式 | 用途 |
|------|------|------|
| `sample.jpg` | JPEG | 标准 JPEG 加载测试 |
| `sample2.jpg` | JPEG | 多图选择测试 |
| `unsupported.psd` | PSD | 不支持的格式测试 |

### 程序化测试图像

Rust 集成测试使用 `imgcore-test-utils` crate 提供的图像生成器，避免依赖外部文件：

```rust
// 渐变图
let img = gradient(256, 256);

// 彩条图（7 段彩色条纹）
let img = color_bars(224, 32);

// 纯色图
let img = solid(0.5, 0.25, 0.75, 1.0, 128, 128);
```

### Fixture 管理

前端测试 fixture 通过 Vitest 的 `setupFiles` 机制集中管理：

```typescript
// src/__tests__/setup.ts
import '@testing-library/jest-dom';

// 全局 mock Tauri API
vi.mock('@tauri-apps/api/core', () => ({
  invoke: vi.fn(),
}));

vi.mock('@tauri-apps/api/event', () => ({
  listen: vi.fn(() => Promise.resolve(() => {})),
}));

// 全局测试辅助函数
globalThis.__TEST_ADD_FILES = vi.fn();
```

## 测试环境矩阵

| 环境 | Rust | 前端 | E2E | 频率 |
|------|------|------|-----|------|
| 开发者本地 | cargo test | vitest | playwright | 每次提交前 |
| CI PR | cargo test | vitest + coverage | playwright | 每个 PR |
| CI main | cargo test + tarpaulin | vitest + coverage | playwright | 每次合并 |
|  nightly | cargo test + tarpaulin | vitest + coverage | playwright | 每日 |

## 测试与 CI 集成

CI 流水线在 `.github/workflows/ci.yml` 中定义，包含以下测试相关阶段：

```mermaid
flowchart TB
    CHECKOUT["检出代码"] --> CACHE["缓存依赖"]
    CACHE --> RUST_CHECK["Rust 静态检查<br/>clippy + fmt"]
    CACHE --> TS_CHECK["TypeScript 检查<br/>tsc --noEmit"]
    RUST_CHECK --> RUST_BUILD["cargo build"]
    TS_CHECK --> FE_BUILD["前端构建<br/>vite build"]
    RUST_BUILD --> RUST_TEST["cargo test"]
    FE_BUILD --> FE_TEST["vitest run --coverage"]
    RUST_TEST --> E2E_PR["E2E 测试<br/>playwright test"]
    FE_TEST --> E2E_PR
    E2E_PR --> COVERAGE["覆盖率门禁检查"]
    COVERAGE --> REPORT["合并报告"]
```

## 测试质量度量

除了代码覆盖率，imgcore 还跟踪以下测试质量指标：

| 指标 | 目标 | 测量方式 |
|------|------|---------|
| 测试通过率 | 100% | CI 结果汇总 |
| 降级检测通过率 | 100% | Watchdog 告警计数 |
| 平均测试执行时间 | < 8 min | CI 流水线时间 |
| 测试用例与代码行比 | ≥ 1:10 | cloc + test count |
| 新增代码测试覆盖 | ≥ 80% | diff 覆盖率分析 |

## 各层详细文档

- [单元测试](./unit-tests) — Rust 单元测试组织、Vitest 前端测试、Mock 策略
- [属性测试](./property-tests) — proptest 策略、WidgetKind 序列化 roundtrip、shriking
- [组件测试](./component-tests) — React Testing Library、Store 测试、快照策略
- [E2E 测试框架](./e2e-framework) — Playwright + tauri-driver、setup/teardown、42 个测试用例
- [Watchdog 守护引擎](./watchdog) — 6 路并行实时监控、3 级终止机制
- [降级检测](./degradation) — 12 条规则、133 个检测点、"降级即错误"原则

---

*"降级即错误"是 imgcore 测试的硬性原则。任何静默降级都被视为严重缺陷。*
