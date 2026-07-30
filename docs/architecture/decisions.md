# 设计决策 (ADRs)

> 本文档记录 imgcore 项目中的关键技术选择、备选方案评估和决策理由。每项决策采用轻量级 ADR 格式：背景、选项、决策、后果。

## 决策全景

```mermaid
flowchart TB
    subgraph Language["语言与平台"]
        ADR1["ADR-001: Rust"]
        ADR5["ADR-005: Rust 2018+ Async"]
    end

    subgraph Framework["桌面框架"]
        ADR2["ADR-002: Tauri 2"]
    end

    subgraph Frontend["前端技术栈"]
        ADR3["ADR-003: React 19"]
        ADR6["ADR-006: Zustand"]
        ADR7["ADR-007: Fluent UI"]
    end

    subgraph Engine["引擎架构"]
        ADR4["ADR-004: DAG 管线"]
    end

    subgraph Build["构建与工具"]
        ADR8["ADR-008: cargo-make"]
    end

    ADR1 --> ADR2
    ADR1 --> ADR4
    ADR1 --> ADR5
    ADR2 --> ADR3
    ADR3 --> ADR6
    ADR3 --> ADR7
    ADR2 --> ADR8
```

---

## ADR-001: 使用 Rust 编写核心图像处理引擎

### 状态

**已采纳** — 贯穿 SP1 到 SP4 的所有实现。

### 背景

imgcore 需要实现一个高性能的图像处理管线，对标 Darktable 和 RAW Therapee 等专业工具。核心需求包括：

- 像素级操作需要在毫秒级完成（1920×1080 分辨率）
- 多线程并行处理多张 RAW 照片
- 安全性：处理来自不受信来源的图像文件（潜在恶意构造的 RAW/EXIF）
- 跨平台支持（Linux 主力，Windows/macOS 作为发布目标）
- 长期维护性：项目生命周期预计 5 年以上

### 备选方案

| 方案 | 优势 | 劣势 |
|------|------|------|
| **C/C++** | 生态最成熟（libraw, lcms2 均为 C 库）；极致性能 | 内存安全风险；构建复杂度极高；缺乏现代工具链 |
| **Rust** | 内存安全保证；零成本抽象；Cargo 包管理；ffi 无缝调用 C 库 | 学习曲线；编译速度；GPU 计算生态尚不成熟 |
| **Python** | 开发速度快；科学计算生态丰富 | 性能不足（Pure Python 无法满足毫秒级要求）；GIL 限制 |
| **Go** | 编译快；并发模型简单 | GC 延迟不可控；图像处理库生态贫瘠 |
| **C# / .NET** | 成熟的桌面应用框架 | 非主流 Linux 平台；运行时依赖 |

### 决策

**使用 Rust**。具体理由：

1. **性能与安全的统一**：Rust 是唯一能同时提供 C/C++ 级别性能和内存安全保障的主流语言。图像处理是典型的"内存安全关键"场景——缓冲区溢出是图像解码器中最常见的安全漏洞类型。
2. **零成本调用 C 库**：通过 `-sys` 绑定和 `libloading`，Rust 可以无缝调用 libraw、lcms2、libheif 等 C 库，同时保持安全包装。
3. **并发编程保障**：Rust 的 `Send + Sync` 约束在编译期防止数据竞争。`rayon` 提供了开箱即用的数据并行，`tokio` 提供了异步 I/O。
4. **跨平台一次编译**：Rust 工具链对 Linux、Windows、macOS 的一等支持。
5. **包管理**：Cargo 的依赖解析、语义版本控制和 workspace 机制降低了多 crate 项目的管理成本。

### 后果

**正面**：
- 编译期捕获了多个潜在的数据竞争问题（如 PluginOpOutput 不是 Send 的检测）
- 零 unsafe 的生产代码（除 plugin 加载的 8 处 libloading 调用外）
- 跨平台构建一致性好

**负面**：
- 编译速度慢（全量编译约 3-5 分钟，增量约 30 秒）
- 团队需要 Rust 学习投入
- 部分 GPU 加速方案（如 wgpu）仍在成熟过程中，暂未采用

---

## ADR-002: 使用 Tauri 2 构建桌面壳

### 状态

**已采纳** — SP3 开始集成，SP4 完整实现。

### 背景

核心图像处理引擎使用 Rust 实现后，需要选择一个桌面框架来构建 GUI。候选框架需要满足：

- 能够使用现代 Web 技术（React/TypeScript）构建 UI
- 与 Rust 后端紧密集成
- 原生性能（不引入 Web 技术栈的额外开销）
- 打包/分发简单
- 库文件体积可控
- 活跃的社区和维护

### 备选方案

| 方案 | 优势 | 劣势 |
|------|------|------|
| **Tauri 2** | 体积极小（~5MB）；Rust 原生；WebView 渲染；安全沙箱 | Tauri 2 较新（2024 年 GA），生态仍在增长 |
| **Electron** | 生态最大；文档丰富；调试工具好 | 体积大（~150MB 基线）；内存占用高；Chromium 捆绑 |
| **Qt (C++/Python)** | 原生性能；成熟的桌面框架 | C++ 版本增加语言复杂度；Python 版本性能瓶颈 |
| **GTK (Rust gtk-rs)** | 原生 Linux 体验；Rust 绑定 | 跨平台体验不一致；UI 开发效率低于 Web 技术 |
| **egui / iced** | 纯 Rust GUI；编译小 | 生态不成熟；缺乏复杂 UI 组件（表格、树形、拖拽） |
| **Flutter** | 跨平台一致；性能好 | Dart 语言增加技术栈复杂度；与 Rust 集成需要 FFI 桥接 |

### 决策

**使用 Tauri 2**。具体理由：

1. **极小体积**：Tauri 2 不使用捆绑的 Chromium，而是使用系统 WebView（Linux WebKitGTK、Windows WebView2、macOS WKWebView）。发布包体积约 5MB，远小于 Electron 的 150MB+。
2. **Rust 原生集成**：Tauri 命令系统直接使用 Rust `#[tauri::command]` 宏，天然适配 imgcore 的 Rust 后端。无需额外的 FFI 或桥接层。
3. **安全架构**：Tauri 2 的安全模型与 imgcore 的三层架构天然匹配——前端在 WebView 沙箱中运行，不能直接访问文件系统。
4. **2.0 稳定版**：截至 2024 年，Tauri 2 已达到 GA，API 稳定。关键特性如 `tauri::State`、事件系统、文件对话框等均完善。
5. **插件生态**：官方插件系统（dialog、fs、shell 等）提供了常见的桌面集成能力。

### 后果

**正面**：
- 发布包 < 10MB（含前端资源）
- 前端与后端通过类型安全的 invoke/event 通信
- 开发体验良好（Vite 热重载 + cargo watch 实时编译）

**负面**：
- 系统 WebView 在不同平台上表现有细微差异（CSS 渲染、字体渲染）
- Linux 上需要 WebKitGTK 运行时，某些最小化 Docker 环境需要额外安装
- Tauri 插件生态仍小于 Electron

---

## ADR-003: 使用 React 19 + TypeScript 构建前端

### 状态

**已采纳** — SP4 完整实现。

### 背景

Tauri 2 使用系统 WebView 渲染 UI，前端层需要选择一个 Web UI 框架。需求包括：

- 声明式 UI 模型，适合复杂的组件状态管理
- 强类型支持，减少运行时错误
- 丰富的组件生态（特别是 DAG 编辑、滑块、颜色选择器等）
- 与前代框架兼容的迁移成本
- 活跃的社区

### 备选方案

| 方案 | 优势 | 劣势 |
|------|------|------|
| **React 19** | 最成熟的声明式框架；React Flow 等生态工具；Hooks 模式简洁 | 虚拟 DOM 有额外开销；大列表需要专门优化 |
| **Vue 3** | 模板语法简洁；响应式系统性能好 | 生态组件不如 React 丰富；DAG 编辑库选择有限 |
| **Svelte 5** | 编译时框架无虚拟 DOM；运行时代码少 | 生态最小；复杂状态管理方案不成熟 |
| **SolidJS** | 细粒度响应式；性能接近原生 JS | 生态最不成熟；学习资源少 |
| **Vanilla JS** | 无框架开销 | 组件化、状态管理、类型安全都需要自建，开发效率低 |

### 决策

**使用 React 19 + TypeScript**。具体理由：

1. **React Flow (xyflow)**：这是选择 React 的最关键理由。`@xyflow/react` 是目前最成熟的 DAG/节点图编辑器库，与 React 深度集成。使用其他框架需要自建 DAG 编辑器或使用质量低得多的替代品。
2. **TypeScript 类型安全**：前端与后端共享大量接口类型（Pipeline、Operator、Schema 等），TypeScript 在编译期捕获接口不匹配错误。
3. **React 19 新特性**：React 19 的并发渲染和改进的 Hooks API 有助于保持 UI 响应性，特别是在处理大量缩略图时。
4. **人才储备**：React 拥有最大的开发者社区，降低项目的人才获取风险。
5. **Fluent UI 支持**：微软的 Fluent UI React 组件库为 React 提供了一级支持。

### 后果

**正面**：
- 60+ 组件的有序开发，组件树清晰
- React Flow 提供了完整的拖拽、缩放、边编辑交互
- Zustand + React 的订阅机制优化了渲染性能（只重绘受影响组件）

**负面**：
- 虚拟 DOM 在处理大型缩略图列表时有性能开销，需要使用虚拟滚动
- 打包体积约 200KB (gzipped)，比框架无关的方案大
- React 的并发模式需要额外注意状态更新顺序

---

## ADR-004: 使用 DAG (有向无环图) 而非线性管线

### 状态

**已采纳** — SP1 核心实现，SP4 前端集成。

### 背景

图像编辑管线有两种主流的组织方式：

- **线性管线**：算子按固定顺序执行，所有照片共享同一个管线结构
- **DAG (有向无环图)**：算子作为节点，数据流作为边，支持分支、合并和非线性结构

### 备选方案

| 方案 | 优势 | 劣势 |
|------|------|------|
| **线性管线** | 简单直观；执行顺序确定；调试容易 | 无法表达分支逻辑（如遮罩、局部调整）；所有调整必须线性叠加 |
| **DAG 图** | 支持分支和合并；高效缓存（子树缓存）；灵活扩展 | 复杂度高；调度和执行更难；UI 交互复杂 |
| **树形管线** | 比 DAG 简单；支持基本分组 | 不支持合并多个分支，表达能力不足 |
| **图层 (Layer) 模型** | 用户理解成本低 | 实现复杂度接近 DAG；合并逻辑隐式，不如 DAG 显式 |

### 决策

**使用 DAG 图**。具体理由：

1. **表达能力强**：DAG 可以表达线性管线无法表达的拓扑结构——例如一张照片同时走"曝光 → 色调曲线"和"裁切"两个分支然后合并，或者使用遮罩进行局部调整。
2. **增量计算优化**：DAG 天然支持子树缓存。当用户修改某个节点的参数时，只需要重新计算该节点的下游子树，上游和无关分支可以从缓存中复用。线性管线即使只改一个参数，也必须从头到尾重新执行。
3. **撤销/重做对齐**：DAG 的节点级粒度使得撤销/重做可以精确到单个操作，而非整个管线快照。
4. **并行执行机会**：同一拓扑层级的节点可以并行执行，这对批量导出时的吞吐提升至关重要。
5. **与插件系统匹配**：每个插件注册为一个节点类型，用户通过添加/连接节点来构建管线。这种模型天然适配"插件商店"生态。

### DAG 与线性管线对比

```mermaid
flowchart LR
    subgraph Linear["线性管线"]
        A1["Input"] --> B1["Exposure"]
        B1 --> C1["ToneCurve"]
        C1 --> D1["Crop"]
        D1 --> E1["Sharpen"]
        E1 --> F1["Output"]
    end

    subgraph DAG["DAG 管线"]
        A2["Input"] --> B2["Exposure"]
        A2 --> C2["Crop"]
        B2 --> D2["ToneCurve"]
        C2 --> E2["Levels"]
        D2 --> F2["ColorBalance"]
        E2 --> F2
        F2 --> G2["Sharpen"]
        G2 --> H2["Output"]
    end
```

| 维度 | 线性管线 | DAG 管线 |
|------|---------|----------|
| 修改 Exposure 后重算范围 | 全部 | 仅 Exposure 下游 |
| 分支支持 | 不支持 | 完全支持 |
| 并行执行 | 无 | 层级内可并行 |
| 缓存粒度 | 最终输出 | 每个中间节点 |
| 用户学习成本 | 低 | 中 |
| 引擎实现复杂度 | 低 | 中高 |

### 后果

**正面**：
- 高效缓存：只重算受影响子树的节点
- 支持高级编辑工作流（局部调整、遮罩、分支管线）
- 并行调度：层级内节点可并行执行

**负面**：
- 需要专门的前端 DAG 编辑器（React Flow）
- 调度器和缓存逻辑复杂（拓扑排序、LRU 缓存、失效传播）
- 用户需要理解"节点"和"边"的概念

---

## ADR-005: Rust 异步运行时与并发模型选择

### 状态

**已采纳** — SP1 至 SP4 持续使用。

### 背景

Rust 生态中有多个异步运行时和并发库。imgcore 需要在以下场景做出选择：

- 文件 I/O 异步操作（解码、编码、磁盘读写）
- CPU 密集型像素计算的并行执行
- 状态共享的同步原语

### 决策

| 领域 | 选择 | 理由 |
|------|------|------|
| **异步运行时** | **tokio** (multi-thread) | 最成熟的异步运行时；生态系统最丰富；文件系统 API 完善 |
| **数据并行** | **rayon** | 工作窃取线程池；与 CPU 密集计算模式天然匹配；自动并行 |
| **同步原语** | **parking_lot** RwLock/Mutex | 比 std 同步原语 3-5 倍更快；不泊松 (poison)；API 更简洁 |
| **通道** | **tokio::sync** watch/mpsc | 与 tokio 运行时集成；watch 适合进度推送，mpsc 适合任务分发 |
| **取消令牌** | **Arc\<AtomicBool\>** | 极轻量；无额外依赖；跨任务传递简单 |

### 线程模型架构

```
┌─────────────────────────────────────────┐
│             主线程 (Main)                │
│  - tokio::Runtime::new()                 │
│  - 初始化引擎组件                         │
│  - 持有 AppStateHandle                    │
│  - Tauri 命令处理                         │
├─────────────────────────────────────────┤
│         tokio 工作线程 (async)            │
│  - 文件 I/O (read/write)                 │
│  - 网络请求 (GPS geocode)                │
│  - 事件推送 (watch channel)              │
├─────────────────────────────────────────┤
│         rayon 线程池 (CPU compute)        │
│  - DAG 节点 process() 调用               │
│  - 像素级计算 (循环/数学运算)             │
│  - 缩略图生成                            │
├─────────────────────────────────────────┤
│         外部线程                         │
│  - libloading 插件调用(!Send 限制)        │
│  - C 库回调                              │
└─────────────────────────────────────────┘
```

### 后果

**正面**：
- tokio + rayon 的组合清晰分离了 I/O 和 CPU 密集任务
- parking_lot 提供了低争用下的高性能同步
- 取消令牌的轻量设计支持细粒度的取消

**负面**：
- 需要小心协调两个线程池之间的数据传递（通过 channel）
- PluginOpOutput 不是 Send，限制了插件节点在 rayon 线程池中的执行

---

## ADR-006: 使用 Zustand 而非 Redux 或 Context

### 状态

**已采纳** — SP4 完整实现。

### 背景

React 前端需要一个状态管理方案。imgcore 有 7 个独立状态分片，涉及多层嵌套的不可变更新（DAG 节点树、四级 Override 链），以及频繁的批量更新（批处理进度每秒更新多次）。

### 备选方案

| 方案 | 优势 | 劣势 |
|------|------|------|
| **React Context** | 内置于 React；无额外依赖 | 频繁更新时性能差；嵌套消费者导致不必要的重渲染；调试困难 |
| **Redux Toolkit** | 成熟；DevTools 强大；中间件生态 | 样板代码多；action/reducer/dispatch 模式对复杂嵌套更新冗长 |
| **Zustand 5** | 极简 API；TypeScript 一流支持；无 Provider 包裹；选择器订阅 | 社区较小；不支持时间旅行调试（firefox） |
| **Jotai / Recoil** | 原子化状态模型；细粒度订阅 | 调试困难；复杂跨原子依赖场景处理麻烦 |
| **MobX** | 响应式自动追踪 | Mutable 模式与 React 不可变文化冲突；隐式依赖难以推理 |

### 决策

**使用 Zustand 5 + Immer 10**。具体理由：

1. **无 Provider 层级**：Zustand store 是独立的 hook，不需要 `<Provider>` 包裹组件树。这简化了组件结构，避免了 Provider 嵌套地狱。
2. **选择器订阅优化渲染**：`useStore(s => s.field)` 只在 `field` 变化时重渲染组件。对 60+ 组件的前端应用，这避免了 Redux 中常见的"一棵子树更新导致整棵组件树重渲染"的问题。
3. **Immer 简化不可变更新**：DAG 节点树的嵌套更新写为原生可变语法：

```typescript
// 使用 Immer 的 Zustand set
const addNode = (node: PipelineNode) =>
  set(produce((state) => {
    state.nodes.push(node);
    state.edges.push(...node.inputs.map((input, i) => ({
      id: nanoid(),
      source: input.sourceId,
      target: node.id,
      sourceHandle: `output-${i}`,
    })));
  }));
```

4. **极简 API**：7 个 store 的平均代码量约 80 行。相比之下，Redux Toolkit 的等效实现需要 3 倍以上的样板代码。
5. **TypeScript 推理**：Zustand 的类型推理无需额外类型声明，自动从初始状态推导。

### 后果

**正面**：
- 7 个 store 总代码量 ~560 行，易于维护
- 组件按需订阅，渲染性能良好
- 无 Provider 嵌套，组件树扁平

**负面**：
- 缺少内建的时间旅行调试（但 undo/redo 由 PipelineStore 自行实现）
- 跨 store 通信需要手动组合（通过 `getState()` 读取其他 store）

---

## ADR-007: 使用 Fluent UI 而非 Material UI 或 Ant Design

### 状态

**已采纳** — SP4 完整实现。

### 背景

需要选择一个 React 组件库来提供基础 UI 组件（按钮、输入框、滑块、下拉菜单、对话框等）。需求包括：

- 专业摄影工具的外观（暗色主题优先）
- 完善的滑块组件（图像参数调整的核心交互）
- 可自定义的主题系统
- 无障碍访问支持
- 轻量级（避免庞大依赖拖慢编译）

### 备选方案

| 方案 | 优势 | 劣势 |
|------|------|------|
| **Fluent UI React v9** | 微软设计语言；滑块/数字框原生质量高；tokens 主题系统强大 | 文档不够完善；社区较小（Microsoft 主导） |
| **Material UI (MUI)** | 最大社区；最丰富的组件；文档极好 | 沉重依赖包；自定义暗色主题需要大量覆盖；滑块组件不符合摄影软件调性 |
| **Ant Design** | 功能丰富；企业级特性 | 中式设计风格；中文字体优化优先；重量级依赖 |
| **shadcn/ui + Radix** | 轻量级；无样式绑定；高度可定制 | 需要自建主题；组件数量有限；需要额外样式方案 |
| **Chakra UI** | 主题系统优秀 | 维护活跃度下降；性能问题 |
| **自建组件** | 完全可控 | 开发成本极高（约需 40+ 基础组件） |

### 决策

**使用 Microsoft Fluent UI React v9**。具体理由：

1. **专业摄影软件调性**：Fluent UI 的设计语言源自 Microsoft 365，具有"工具感"而非"消费感"。强调信息密度、键盘可访问性和精确控制——这正是摄影软件需要的体验。
2. **高质量的滑块与数字框**：图像参数调整的核心交互是滑块（Exposure/Levels/Hue 等）。Fluent UI 的 `Slider` 和 `NumberField` 组件支持步进、范围约束、键盘导航，开箱即用。
3. **tokens 主题系统**：Fluent UI v9 使用 Design Token 而非 CSS-in-JS 或内联样式。自定义暗色主题只需覆写 token 值：

```typescript
import { createLightTheme, createDarkTheme, FluentProvider } from '@fluentui/react-components';

const imgcoreTheme = createDarkTheme({
    colorNeutralBackground1: '#1a1a1a',
    colorBrandBackground: '#0078d4',
    // ... 200+ tokens
});
```

4. **图标库**：`@fluentui/react-icons` 提供了 10000+ 矢量图标，涵盖摄影所需的所有图标（曝光、饱和度、裁切等）。
5. **无障碍**：Fluent UI 经过 Microsoft 内部的无障碍审计，符合 WCAG 2.1 AA 标准。

### 后果

**正面**：
- 一致的视觉语言，10 个 Widget 类型共用基础组件
- 暗色主题开箱即用，仅需少量 token 定制
- 滑块交互质量高，参数调整体验流畅

**负面**：
- 部分高级组件（如非标准 Curve 编辑器）需要自建
- Fluent UI 的 Tree 和 Menu 组件复杂场景下需要额外学习
- 社区第三方组件少，大部分需要自建

---

## ADR-008: 使用 cargo-make 作为构建调度器

### 状态

**已采纳** — SP4 完整实现。

### 背景

imgcore 是多语言项目（Rust 后端 + TypeScript 前端 + 多种脚本 + 测试 + CI/CD），需要一个统一的构建调度工具来：

- 协调前后端构建步骤
- 运行测试套件（Rust unit + TypeScript unit + E2E）
- 执行代码质量检查（clippy / eslint / prettier / tsc）
- 生成发布产物

### 备选方案

| 方案 | 优势 | 劣势 |
|------|------|------|
| **cargo-make** | Rust 原生；TOML 配置；支持 task 依赖；跨平台 | 需要单独安装 `cargo install cargo-make` |
| **Makefile** | 系统内置；通用 | 跨平台兼容性差（Windows 需要 WSL）；依赖追踪弱 |
| **Justfile** | 简洁语法；跨平台 | 生态小；复杂并行任务控制弱 |
| **npm scripts** | 前端团队熟悉 | 不支持 Rust 测试和检查；并行任务控制弱 |
| **Task (go-task)** | YAML 配置；跨平台 | 需要额外安装；Rust 生态不熟悉 |

### 决策

**使用 cargo-make**。具体理由：

1. **Task 依赖图**：cargo-make 原生支持 task 的 `dependencies` 和前置/后置钩子，与 imgcore 的多步骤构建流程天然匹配：

```toml
[tasks.check]
dependencies = ["check-rust", "check-ts", "check-fmt", "check-lint"]

[tasks.test]
dependencies = ["test-rust", "test-frontend"]

[tasks.release]
dependencies = ["build-release", "test-e2e", "package"]
```

2. **Rust 原生集成**：cargo-make 用 TOML 配置（`Makefile.toml`），与 Rust 生态一致。可以内联调用 `cargo` 命令。
3. **跨平台统一**：所有开发者和 CI 使用相同的 `Makefile.toml`，平台差异由 cargo-make 处理。
4. **CI/CD 集成**：cargo-make 的命令与 GitHub Actions 的 workflow 步骤映射清晰。

### 常用 task 清单

| Task | 命令 | 执行内容 |
|------|------|---------|
| `dev` | `cargo make dev` | 启动前后端开发模式 |
| `check` | `cargo make check` | 完整质量检查（Rust + TS + 格式化 + Lint） |
| `test` | `cargo make test` | 运行所有测试 |
| `e2e` | `cargo make e2e` | 构建发布版 + 运行 E2E 测试 |
| `release` | `cargo make release` | 构建发布产物 |
| `clean` | `cargo make clean` | 清理构建产物 |
| `check-quick` | `cargo make check-quick` | 快速检查（跳过格式化和 Lint） |

### 后果

**正面**：
- 所有构建步骤统一入口（`cargo make <task>`）
- CI workflow 与本地开发使用完全相同的命令
- 开发者无需记忆多套构建命令

**负面**：
- 需要安装 `cargo install cargo-make`
- 相比 Makefile，cargo-make 的并行执行控制不如 GNU Make 灵活

---

## 决策演化

部分决策随着项目进展而演化：

```mermaid
timeline
    title 关键决策时间线
    SP1 : ADR-001 选 Rust : ADR-004 选 DAG : ADR-005 选 tokio+rayon
    SP2 : 确认 Rust 选型 : 增加 lcms2 做色彩管理
    SP3 : ADR-002 选 Tauri 2 : ADR-008 选 cargo-make
    SP4 : ADR-003 选 React 19 : ADR-006 选 Zustand : ADR-007 选 Fluent UI
    SP5+ : 可能引入 wgpu GPU 加速 : 可能引入 Tauri 移动端
```

### 废止的决策

本项目中暂无废止的 ADR。所有已采纳的决策保持有效。

### 待定决策 (SP5+)

| 决策 | 状态 | 预计版本 |
|------|------|---------|
| GPU 加速方案 (wgpu vs Vulkan) | 待评估 | SP5 |
| C2PA 签名实现 | 待规划 | SP5+ |
| 远程存储支持 (S3/WebDAV) | 待规划 | SP6+ |
| Mobile 支持 (Tauri Mobile) | 待规划 | SP6+ |

---

*本文档与代码同步更新。新的架构决策应按照 ADR 模板记录在此文件中。*
