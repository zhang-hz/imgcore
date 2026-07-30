# 单元测试

> 本文档详细介绍 imgcore 的单元测试策略，涵盖 Rust 后端测试的组织方式、前端 Vitest 测试框架的配置、Mock 策略以及测试 Fixture 管理体系。

## Rust 单元测试

imgcore 后端由 15 个 Rust crate 组成，每个 crate 都配有完整的单元测试。测试按层级组织在两种位置：

- **内联测试**（`#[cfg(test)] mod tests`）：位于每个源文件末尾，测试私有函数和内部逻辑
- **集成测试**（`tests/` 目录）：位于每个 crate 根目录下的 `tests/` 文件夹，测试公共 API 的行为

```mermaid
flowchart TB
    subgraph CRATE["crate 目录结构"]
        SRC["src/"]
        TESTS_DIR["tests/"]
    end

    subgraph SRC_CONTENT["src/ 内部"]
        LIB_RS["lib.rs<br/>模块声明"]
        MODULE_RS["module.rs"]
        MOD_TESTS["#[cfg(test)]<br/>mod tests { ... }"]
    end

    subgraph TESTS_CONTENT["tests/ 内部"]
        INTEGRATION["*_test.rs<br/>集成测试文件"]
    end

    MODULE_RS --> MOD_TESTS
    TESTS_DIR --> INTEGRATION
```

### Crate 测试概览

| Crate | 测试文件 | 测试内容 | 数量（约） |
|-------|---------|---------|-----------|
| `imgcore-buffer` | `image_test.rs`, `aligned_test.rs`, `colorspace_test.rs`, `inspect_test.rs` | 图像创建、内存对齐、色彩空间、克隆语义 | 20+ |
| `imgcore-dag` | `dag_test.rs`, `scheduler_concurrency.rs`, `watchdog_test.rs` | 图操作、拓扑排序、循环检测、并发调度 | 15+ |
| `imgcore-schema` | `schema_test.rs` | 参数 Schema 验证、默认值、边界条件 | 10+ |
| `imgcore-ops-sdk` | `traits_test.rs` | 算子 trait 实现、上下文传递 | 8+ |
| `imgcore-ops-builtin` | `ops_real_test.rs`, `visual_diff.rs` | 内置算子计算正确性、视觉对比 | 12+ |
| `imgcore-io` | `format_test.rs`, `registry_test.rs`, `metadata_test.rs` | 格式注册、编解码、元数据 | 15+ |
| `imgcore-meta` | `bag_test.rs` | 元数据包操作、序列化 | 8+ |
| `imgcore-color` | `lut_test.rs` | 色彩变换、3D LUT 插值 | 10+ |
| `imgcore-state` | `state_test.rs`, `settings_test.rs`, `library_test.rs` | 状态管理、设置读写、文件库操作 | 12+ |
| `imgcore-tasks` | `batch_test.rs`, `cancel_test.rs`, `progress_test.rs`, `parallel_test.rs` | 批处理调度、取消、进度、并发 | 15+ |
| `imgcore-thumb` | `thumb_test.rs`, `thumb_concurrent_test.rs` | 缩略图生成、并发缓存 | 8+ |
| `imgcore-plugin` | `plugin_test.rs`, `permissions_test.rs` | 插件加载、权限管理 | 10+ |
| `imgcore-gps` | `provider_test.rs` | GPS 提供商接口 | 6+ |
| `imgcore-tui` | `command_test.rs`, `state_test.rs` | Tauri 命令路由、AppState 操作 | 10+ |
| `imgcore-test-utils` | `e2e_tests.rs`, `e2e_category*.rs` | 测试工具自身的验证、6 类 E2E 场景 | 30+ |

### 典型测试模式

#### 模式 1：三阶段测试（Arrange-Act-Assert）

Rust 测试遵循经典的 Arrange-Act-Assert 模式，确保每个测试职责单一、可读性强。

```rust
// crates/imgcore-dag/tests/dag_test.rs
#[test]
fn test_add_node() {
    // Arrange: 创建空图
    let mut g = imgcore_dag::Graph::new();
    let img = Arc::new(ImageF32::new(4, 4, 4, ColorSpaceTag::LinearRgb).unwrap());
    let op = Box::new(imgcore_ops_sdk::MemoryInput::new("test_in", img));

    // Act: 添加节点
    let id = g.add_node(op);

    // Assert: 验证节点计数和可检索性
    assert_eq!(g.node_count(), 1);
    assert!(g.get_node(id).is_some());
}
```

#### 模式 2：错误路径测试

每个可能返回 `Result` 的函数都配有一个测试验证错误路径。

```rust
// crates/imgcore-dag/tests/dag_test.rs
#[test]
fn test_connect_no_cycle() {
    let mut g = imgcore_dag::Graph::new();
    let img = Arc::new(ImageF32::new(4, 4, 4, ColorSpaceTag::LinearRgb).unwrap());
    let a = g.add_node(Box::new(imgcore_ops_sdk::MemoryInput::new("a", Arc::clone(&img))));
    let b = g.add_node(Box::new(imgcore_ops_sdk::MemoryInput::new("b", img)));

    // 正向路径：A → B 应该成功
    assert!(g.connect(a, 0, b, 0).is_ok());
    // 反向路径：B → A 创建循环，应该失败
    assert!(g.connect(b, 0, a, 0).is_err());
}
```

#### 模式 3：不变量测试

不变量是测试中最有力的断言——无论输入如何，某些属性必须始终成立。

```rust
// crates/imgcore-buffer/tests/inspect_test.rs
#[test]
fn test_stride_always_aligned() {
    // 无论图像尺寸如何，stride 必须是 64 字节对齐
    for w in &[1, 2, 3, 4, 8, 15, 16, 100, 127, 128, 1921] {
        let img = ImageF32::new(*w, 1, 4, ColorSpaceTag::Srgb).unwrap();
        assert_eq!(img.stride_bytes() as usize % 64, 0,
            "width={} stride must be 64-byte aligned", w);
    }
}
```

### 集成测试：imgcore-test-utils

`imgcore-test-utils` 是一个特殊的测试工具 crate，提供三类核心能力：

#### 1. 程序化图像生成

不需要依赖外部图像文件即可生成测试图像：

```rust
use imgcore_test_utils::{gradient, color_bars, solid};

// 渐变图：从左到右从黑到白渐变
let gradient_img = gradient(256, 256);
// gradient(0,0) = black → gradient(255,0) = white

// 彩条图：7 段彩色条纹（白/黄/青/绿/品/红/蓝）
let bars_img = color_bars(224, 32);

// 纯色图：RGBA 均匀值
let solid_img = solid(0.5, 0.25, 0.75, 1.0, 128, 128);
```

#### 2. 跨 crate E2E 场景

模拟从图像加载到 DAG 处理到输出的完整链路：

```rust
// crates/imgcore-test-utils/tests/e2e_category1_plugin.rs
#[test]
fn e2e_plugin_load_and_run() {
    // 加载一个内置算子插件
    // 创建输入图像
    // 执行处理
    // 验证输出
}
```

#### 3. 并发测试辅助

```rust
// crates/imgcore-test-utils/tests/e2e_category4_concurrency.rs
#[test]
fn e2e_concurrent_dag_evaluation() {
    // 创建多个线程同时评估不同 DAG
    // 验证没有数据竞争和死锁
}
```

### 测试组织原则

1. **每个公共函数至少有一个正向和一个负向测试**
2. **每个不变量在测试中以显式断言声明**
3. **边界条件（0、1、最大值、空值）单独测试**
4. **并发测试使用 `#[test]` 而不是 `#[tokio::test]`，除非测试异步代码**
5. **慢测试（> 100ms）放在 `#[ignore]` 属性后，CI 中通过 `--include-ignored` 选择性运行**

```rust
#[test]
#[ignore] // 慢测试：仅在完整 CI 流水线中运行
fn test_large_graph_evaluation() {
    // 创建包含 10,000 个节点的大图
}
```

## 前端 Vitest 测试

前端测试使用 Vitest 4.x 作为测试运行器，配合 jsdom 模拟浏览器环境。

### 配置详解

```typescript
// frontend/vitest.config.ts
import { defineConfig } from 'vitest/config';
import react from '@vitejs/plugin-react';
import path from 'path';

export default defineConfig({
  plugins: [react()],
  test: {
    environment: 'jsdom',          // 使用 jsdom 模拟 DOM
    globals: true,                  // 全局注入 describe/it/expect
    setupFiles: ['./src/__tests__/setup.ts'], // 启动文件
    include: ['src/**/*.test.{ts,tsx}'],       // 测试文件匹配模式
    coverage: {
      provider: 'v8',
      reporter: ['text', 'lcov', 'html'],
      lines: 75,
      branches: 65,
      functions: 70,
      statements: 75,
    },
  },
  resolve: {
    alias: {
      '@': path.resolve(__dirname, './src'), // 路径别名
    },
  },
});
```

### Fixture 与 Setup

```typescript
// frontend/src/__tests__/setup.ts
import '@testing-library/jest-dom';

// 全局 Mock Tauri API
// 前端在 WebView 中运行，Tauri API 在测试环境中不可用
// 因此需要在全局范围内 mock 所有 Tauri 调用
vi.mock('@tauri-apps/api/core', () => ({
  invoke: vi.fn().mockResolvedValue([]),
}));

vi.mock('@tauri-apps/api/event', () => ({
  listen: vi.fn(() => Promise.resolve(() => {})),
}));

// 暴露给 E2E 测试的全局 hook（仅在测试环境使用）
globalThis.__TEST_ADD_FILES = vi.fn();
```

### Mock 策略

前端测试采用多层 Mock 策略，由外到内逐层隔离。

```mermaid
flowchart TB
    subgraph LAYER1["第一层: 跨进程 Mock"]
        TAURI["Tauri IPC 接口<br/>@tauri-apps/api<br/>invoke / listen"]
    end

    subgraph LAYER2["第二层: 渲染 Mock"]
        FLUENT["Fluent UI 组件<br/>保留渲染能力<br/>不 Mock"]
        REACT_FLOW["React Flow<br/>简化渲染<br/>Mock 部分事件"]
    end

    subgraph LAYER3["第三层: 数据 Mock"]
        STORE["Zustand Store<br/>直接调用 setState<br/>不 Mock"]
        API["API 调用<br/>invoke 返回固定数据"]
    end

    LAYER1 --> LAYER2 --> LAYER3
```

**Mock 原则**：

1. **最小 Mock**：只在必须跨进程通信的地方 Mock（Tauri invoke/listen），不 Mock 业务逻辑
2. **状态管理不 Mock**：Zustand Store 直接使用真实实现，通过 `setState` 注入测试数据
3. **Fluent UI 不 Mock**：组件测试使用真实的 Fluent UI 主题包裹，验证实际渲染效果
4. **Mock 替换函数而非模块**：使用 `vi.fn()` 创建 spy 函数，保留模块的其他导出

```typescript
// ✅ 正确做法：Mock 最小接口
vi.mock('@tauri-apps/api/core', () => ({
  invoke: vi.fn().mockResolvedValue([]),
}));

// ❌ 错误做法：过度 Mock 内部模块
vi.mock('../stores/useAppStore'); // 不要 Mock Store
```

### 测试夹具辅助函数

```typescript
// 通用的 Fluent UI 包裹函数
function withFluent(ui: React.ReactElement) {
  return render(<FluentProvider theme={webLightTheme}>{ui}</FluentProvider>);
}

// 通用的 Store 重置函数
function resetAllStores() {
  useAppStore.setState({
    mode: 'edit', library: [], activeFileId: null, isDirty: false,
  });
  useFilmstripStore.setState({
    thumbnails: {}, selectedIds: [], filterMode: 'all',
    filterGroupId: null, searchQuery: '', sortMode: 'name',
    sortDirection: 'asc', thumbnailSize: 'medium', scrollTop: 0,
  });
  // ... 重置其他 Store
}
```

## Store 测试

Zustand Store 的测试策略与组件测试不同——它们不依赖渲染，直接调用 Store 的 API 方法进行验证。

```typescript
describe('useAppStore', () => {
  beforeEach(() => {
    useAppStore.setState({
      mode: 'edit', library: [], activeFileId: null, isDirty: false,
    });
  });

  it('应切换编辑/批处理模式', () => {
    expect(useAppStore.getState().mode).toBe('edit');
    useAppStore.getState().toggleMode();
    expect(useAppStore.getState().mode).toBe('batch');
    useAppStore.getState().toggleMode();
    expect(useAppStore.getState().mode).toBe('edit');
  });

  it('应添加和删除文件', () => {
    useAppStore.getState().addFiles([
      { id: '1', path: '/a.jpg', name: 'a.jpg', size: 0, mtime: 0 },
    ]);
    expect(useAppStore.getState().library.length).toBe(1);
    useAppStore.getState().removeFiles(['1']);
    expect(useAppStore.getState().library.length).toBe(0);
  });
});
```

Store 测试的核心原则：
- **不渲染组件**：直接调用 `useAppStore.getState().action()` 和 `useAppStore.setState()`
- **测试状态转换**：验证 `before → action → after` 的状态变化
- **测试边界条件**：空数组、null、undefined、重复添加、越界索引
- **测试副作用**：某些 action 会触发其他 Store 的更新（如 `clearPipeline` 会重置 `isDirty`）

## Widget 组件测试

Widget 测试验证 14 种参数控件的渲染和交互。

```typescript
describe('SliderWidget', () => {
  it('渲染标签并响应 onChange', () => {
    const onChange = vi.fn();
    withFluent(
      <SliderWidget label="曝光" value={0} min={-5} max={5} onChange={onChange} />,
    );
    expect(screen.getByText('曝光')).toBeDefined();
  });

  it('显示当前值', () => {
    const onChange = vi.fn();
    withFluent(
      <SliderWidget label="亮度" value={1.5} min={0} max={3} onChange={onChange} />,
    );
    const inputs = screen.getAllByDisplayValue('1.5');
    expect(inputs.length).toBe(2); // Slider + Number input
  });
});
```

Widget 测试的关键验证点：
1. **渲染**：标签、值、占位符是否正确显示
2. **交互**：点击/滑动/输入是否触发 onChange
3. **禁用状态**：disabled 属性下是否阻止交互
4. **边界约束**：值是否被 min/max 范围限制

## 快照测试策略

imgcore 不依赖传统的 UI 快照测试（如 Jest snapshots），原因如下：

1. **Fluent UI 主题复杂**：快照文件会包含大量主题 token，可读性差
2. **React 18 并发模式**：渲染顺序在并发模式下不稳定
3. **维护成本高**：UI 调整频繁，快照更新导致噪声

取而代之的策略：

| 传统快照 | imgcore 替代方案 |
|---------|----------------|
| `toMatchSnapshot()` | `toBeVisible()` + `toContainText()` 显式断言 |
| 自动快照更新 | 手动验证关键属性（`data-testid`、role、text） |
| 大快照文件 | 小的、聚焦的断言块 |

```typescript
// ❌ 不这么做
expect(container).toMatchSnapshot();

// ✅ 应该这么做
expect(screen.getByText('曝光')).toBeDefined();
expect(screen.getByRole('slider')).toBeDefined();
expect(screen.getByDisplayValue('0')).toBeDefined();
```

## 测试文件清单

### Rust（90+ 测试）

```
crates/imgcore-buffer/tests/
  ├── aligned_test.rs        内存对齐不变量
  ├── colorspace_test.rs     色彩空间转换
  ├── image_test.rs          图像创建与属性
  ├── inspect_test.rs        像素级检查
  └── proptest.rs            属性测试（另见属性测试文档）

crates/imgcore-dag/tests/
  ├── dag_test.rs            图操作基础
  ├── proptest.rs            属性测试
  ├── scheduler_concurrency.rs 并发调度
  └── watchdog_test.rs       Watchdog 集成
  ...
```

### TypeScript（20+ 测试）

```
frontend/src/__tests__/
  ├── App.test.tsx           应用级渲染测试
  ├── stores.test.ts         Zustand Store 测试（6 个 Store）
  ├── widgets.test.tsx       Widget 组件测试（5 个 Widget）
  ├── components/
  │   ├── FilmstripPanel.test.tsx  胶片条面板
  │   └── PipelineEditor.test.tsx  管线编辑器
  └── setup.ts               Fixture 与 Mock 初始化
```

## 测试最佳实践

### Rust

1. **使用 `assert!` / `assert_eq!` / `assert_ne!`**：提供有意义的错误消息
2. **`unwrap()` 在测试中可接受**：失败即测试失败，符合预期
3. **`#[should_panic]` 谨慎使用**：优先使用 `Result` 的错误路径测试
4. **测试模块化**：一个测试文件不要超过 200 行
5. **并发测试命名**：以 `concurrent_` 为前缀

### TypeScript

1. **`describe` 嵌套不超过两层**
2. **`beforeEach` 重置所有状态**：避免测试间泄漏
3. **使用 `getByRole` 优先于 `getByTestId`**：更接近用户视角
4. **`waitFor` 处理异步渲染**：React 状态更新是异步的
5. **`userEvent` 替代 `fireEvent`**：更真实地模拟用户交互

---

*"降级即错误"是 imgcore 测试的硬性原则。任何静默降级都被视为严重缺陷。*
