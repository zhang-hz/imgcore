# 技术栈

本文档记录 imgcore 前端的技术选型、版本清单、选型理由以及各技术的集成方式。

## 技术栈总览

| 类别 | 技术 | 版本 | 用途 |
|------|------|------|------|
| UI 框架 | React | ^19.0 | 组件模型与渲染 |
| 开发语言 | TypeScript | ^5.6 | 类型安全 |
| 构建工具 | Vite | ^6.0 | 开发服务器 + 生产打包 |
| 桌面壳层 | Tauri | ^2.2 | WebView 包装 + IPC 桥接 |
| UI 组件库 | Fluent UI React v9 | ^9.56 | 基础 UI 组件与设计系统 |
| 状态管理 | Zustand | ^5.0 | 轻量 Store 状态管理 |
| DAG 管线编辑器 | React Flow | ^12.0 | 管线节点图编辑 |
| Schema 校验 | AJV | ^8.17 | JSON Schema draft-07 验证 |
| 拖放 | @dnd-kit | ^6.1 | 插件 → DAG 拖放 |
| 虚拟滚动 | react-window | ^1.8 | 缩略图虚拟列表 |
| 图标 | Phosphor Icons | ^2.1 | UI 图标系统 |
| 色彩处理 | culori | ^4.0 | 前端色彩空间转换、色板计算 |
| CSS 方案 | CSS Modules + Fluent UI tokens | - | 样式隔离与主题令牌 |
| 单元测试 | Vitest | ^2.1 | 组件与逻辑测试 |
| 组件测试 | Testing Library | ^16.0 | React 组件交互测试 |

## 架构决策记录

```mermaid
graph TB
    subgraph "Layer 1: Web Frontend"
        A[React 19] --> B[Fluent UI v9]
        A --> C[React Flow 12]
        A --> D[Zustand 5 Stores]
        B --> E[基础组件: Button/Dialog/Menu]
        C --> F[自定义 DagNode/DagEdge]
        D --> G[7 个领域 Store]
        H[Vite 6] --> A
    end
    
    subgraph "Layer 2: Tauri Shell"
        I[Tauri 2.2 Core]
        J[WebView]
        K[IPC Bridge]
    end
    
    subgraph "Layer 3: Rust Backend"
        L[56 个 invoke Commands (v2 API)]
        M[6 个 AppEvent]
    end
    
    A --> J
    K --> L
    M --> K
    H --> I
```

### 关键决策速览

| 决策 | 选择 | 被否决方案 | 理由 |
|------|------|-----------|------|
| UI 框架 | React 19 | Vue 3 / Svelte | 生态最成熟, React Flow 仅 React 可用 |
| 状态管理 | Zustand 5 | Redux Toolkit / Jotai | 样板代码少 60%, 按领域拆分灵活 |
| UI 组件库 | Fluent UI v9 | Material UI / Ant Design | 与 Tauri 原生风格协调, 自定义令牌能力强 |
| DAG 渲染 | React Flow | 自建 Canvas / D3 | 社区成熟, 内置拖放/连线/缩放 |
| CSS 方案 | CSS Modules | Tailwind / styled-components | 零运行时, Vite 原生支持 |
| Schema 驱动 | AJV | zod / io-ts | 需匹配后端 JSON Schema draft-07 |

---

## React 19

### 为何升级到 React 19

React 19 是 React 近年最重要的版本更新, 引入多项直接提升开发体验和性能的特性:

1. **React Compiler (原 Forget)**: 自动记忆化, 消除手动 `useMemo`/`useCallback`/`React.memo` 心智负担
2. **`use()` Hook**: 在渲染阶段直接读取 Promise 和 Context, 简化异步数据流
3. **Actions**: 内置表单和异步操作的状态管理, 统一 `pending`/`error`/`optimistic` 处理
4. **ref 作为 props**: 不再需要 `forwardRef`
5. **`useOptimistic()`**: 乐观更新原生支持, 匹配参数滑块的即时反馈场景

### 在 Tauri 环境中的限制

Tauri 的 WebView 基于系统原生渲染引擎 (Linux: WebKitGTK), 非完整浏览器环境:

- **Server Components 不可用**: Tauri 无 Node.js 服务器端, RSC 在桌面应用场景无意义
- **部分新 API 需 polyfill**: 但 React 19 核心特性在 WebView 中均可用
- **React 19 稳定**: Tauri 2.2 使用的 WebKitGTK 版本支持所有需要的现代 JavaScript 特性

### 关键使用模式

```tsx
// 使用 use() 读取 Tauri 命令结果
function PluginList() {
  const plugins = use(fetchPlugins()); // use() 在 Suspense 边界内
  return plugins.map(p => <PluginCard key={p.id} plugin={p} />);
}

// 使用 Action 处理参数编辑提交
function ParamSlider({ paramKey, value, onChange }) {
  const [pending, startAction] = useTransition();
  return (
    <Slider
      value={value}
      onChange={(v) => startAction(() => onChange(v))}
    />
  );
}
```

---

## TypeScript 严格模式

### 配置

```json
{
  "compilerOptions": {
    "strict": true,
    "noUncheckedIndexedAccess": true,
    "exactOptionalPropertyTypes": false,
    "paths": {
      "@/*": ["./src/*"]
    }
  }
}
```

### 类型安全策略

| 策略 | 示例 | 说明 |
|------|------|------|
| Branded Types | `type NodeId = string & { __brand: 'NodeId' }` | 区分不同 ID 类型, 防止参数错传 |
| Discriminated Unions | `type BatchState = \| 'idle' \| 'running' \| 'done' \| 'error'` | 穷举所有状态, 编译检查未处理分支 |
| Template Literals | `type WidgetEvent = \`widget:${WidgetKind}:change\`` | 事件名类型安全 |
| `satisfies` | `const WIDGET_MAP satisfies Record<WidgetKind, Component>` | 确保映射表覆盖所有枚举值 |

### 与后端的类型约定

前后端通过 JSON 通信, 前端维护与后端 Rust 结构体对应的 TypeScript 接口:

```
Rust serde struct  ←→  JSON  ←→  TypeScript interface

如:
ImageInputOp { source: PathBuf }
  → {"source": "/photos/img001.raf"}
  → interface { source: string }
```

`types/` 目录下的文件直接映射 `crates/` 中的 Rust 结构体, 保持字段名一致 (snake_case)。

---

## Vite 6

### 为何选择 Vite

1. **原生 ESM**: 开发服务器按需编译, 大型项目启动 < 2s
2. **HMR 极快**: 修改组件后毫秒级热更新, 不丢失状态
3. **Tauri 集成**: Vite 的 `devUrl` 直接配置到 `tauri.conf.json`
4. **CSS Modules 零配置**: 文件命名 `*.module.css` 自动启用
5. **构建优化**: Rollup 4 打包, 自动代码分割, CSS 压缩

### Vite 配置

```ts
// vite.config.ts
import { defineConfig } from 'vite';
import react from '@vitejs/plugin-react';

export default defineConfig({
  plugins: [react()],
  resolve: {
    alias: { '@': '/src' },
  },
  server: {
    port: 1420,          // 与 Tauri 约定端口
    strictPort: true,    // 端口被占用时报错而非自动切换
  },
  build: {
    target: 'esnext',    // WebView 现代引擎
    chunkSizeWarningLimit: 500,
    rollupOptions: {
      output: {
        manualChunks: {
          'fluent': ['@fluentui/react-components'],
          'react-flow': ['@xyflow/react'],
          'vendor': ['react', 'react-dom'],
        },
      },
    },
  },
});
```

### 环境变量

| 变量 | 用途 |
|------|------|
| `VITE_TAURI_DEBUG` | 调试模式开关 |
| `VITE_FS_WATCH_POLL_INTERVAL` | Tauri 文件系统监听轮询间隔 |

---

## Fluent UI React v9

### 为何选择 Fluent UI v9

1. **微软官方维护**: 长期支持, 与 Tauri (微软系工具链) 风格一致
2. **可定制性**: `createLightTheme`/`createDarkTheme` API 允许注入自定义设计令牌
3. **无障碍**: ARIA 属性内置, 键盘导航原生支持
4. **组件覆盖**: Button, Dialog, Dropdown, Menu, Tooltip, Tab 等基础组件开箱即用
5. **React 19 兼容**: v9.56+ 完全支持 React 19

### 与自定义设计系统的关系

Fluent UI 提供基础组件骨架, imgcore 通过 BrandTheme 注入自定义令牌覆盖默认外观:

```tsx
// styles/fluentTheme.ts
import { createDarkTheme, type BrandVariants } from '@fluentui/react-components';

const imgcoreBrand: BrandVariants = {
  10: '#06060a',
  50: '#1a1a2e',
  100: '#2d2d5e',
  // ... 自定义品牌色
};

export const imgcoreTheme = createDarkTheme(imgcoreBrand);
```

未覆盖的令牌保持 Fluent UI 默认值, 自定义部分在 `tokens.css` 中定义:

| 用途 | Fluent UI 令牌 | 自定义令牌 |
|------|---------------|-----------|
| 背景色 | `colorNeutralBackground1` | `--clr-bg-surface` |
| 文字色 | `colorNeutralForeground1` | `--clr-text-primary` |
| 主题色 | `colorBrandForeground1` | `--clr-accent` |

### 使用的 Fluent UI 组件

| 类别 | 组件 | 自定义程度 |
|------|------|-----------|
| 基础 | `Button`, `ToggleButton`, `MenuButton` | 低 (仅主题色) |
| 输入 | `Slider`, `Switch`, `Dropdown`, `Input`, `Textarea` | 中 (扩展 Props) |
| 弹窗 | `Dialog`, `Tooltip`, `Popover`, `Menu` | 低 |
| 布局 | `TabList`, `Tab`, `Accordion`, `Splitter` | 低 |
| 反馈 | `Spinner`, `ProgressBar`, `Badge` | 中 |
| 数据 | `Tree`, `TreeItem` | 低 |

### Widget 控件的选择策略

Fluent UI 提供基础 `Slider`/`Switch`/`Dropdown`, 但 imgcore 的 Widget 控件在 Fluent 组件之上封装了额外功能:

```
Fluent UI Slider
  → imgcore SliderWidget (增加: Shift+精细控制, 双击复位, 对数刻度, onDragStart/End)

Fluent UI Switch
  → imgcore BoolWidget (增加: 自定义标签布局, 覆盖指示器集成)

Fluent UI Dropdown
  → imgcore EnumWidget (增加: 搜索过滤, 键盘导航增强)
```

复杂控件 (CurveWidget, MaskHlsWidget等) 完全自定义 Canvas 渲染, 不依赖 Fluent UI。

---

## Zustand 5

### 为何选择 Zustand

| 维度 | Zustand 5 | Redux Toolkit | Jotai |
|------|-----------|---------------|-------|
| 样板代码 | 极少 (5-10 行/store) | 中等 (slice + reducer) | 极少 |
| 包体积 | ~2KB | ~12KB | ~3KB |
| TypeScript 支持 | 优秀 | 优秀 | 良好 |
| 学习曲线 | 低 | 中 | 低 |
| 中间件 | 原生 | 内置 | 无 |
| 跨 Store 通信 | `getState()` 直接调用 | 需订阅 store | 需 Provider |

### Zustand 5 新特性利用

Zustand 5 相比 v4 的关键改进:

1. **`useStore` 泛型简化**: 不再需要 `UseBoundStore` 包装类型
2. **`persist` 中间件改进**: 自定义序列化, 支持 `Map`/`Set`
3. **`subscribeWithSelector` 原生**: 按字段订阅, 精确控制重渲染
4. **`combine` 移除**: 推荐纯 TypeScript 类型推导

### 前端 Store 架构 (7 Stores)

```mermaid
graph TB
    subgraph "Zustand 5 Stores"
        APP[useAppStore<br/>全局/路由模式]
        FLM[useFilmstripStore<br/>文件/缩略图/选择]
        PLG[usePluginStore<br/>插件列表/搜索]
        PLN[usePipelineStore<br/>DAG 节点/边]
        OVR[useOverrideStore<br/>覆盖层级/值]
        BTH[useBatchStore<br/>批处理队列/进度]
        SET[useSettingsStore<br/>应用设置]
    end
    
    APP -->|setMode| FLM
    APP -->|setMode| PLN
    APP -->|setMode| BTH
    
    FLM -->|selectedIds| BTH
    PLN -->|selectedNode| OVR
    OVR -->|getEffectiveValue| PLN
    
    BTH ---|batch_progress event| BTH
    PLN ---|preview_updated event| PLN
```

### Store 设计原则

1. **每个 Store 一个领域**: 不互相 import, 通过 `getState()`/`setState()` 通信
2. **Action 内部处理异步**: Tauri `invoke` 调用封装在 store action 中
3. **Computed 字段**: 使用 `readonly` 标记, 暗示需在 action 或 selector 中计算
4. **浅比较**: 默认使用 `shallow` 避免非必要重渲染

```ts
// Store 标准模板
import { create } from 'zustand';
import { subscribeWithSelector } from 'zustand/middleware';

interface ExampleState {
  data: string[];
  loading: boolean;
  fetch: () => Promise<void>;
}

const useExampleStore = create<ExampleState>()(
  subscribeWithSelector((set, get) => ({
    data: [],
    loading: false,
    fetch: async () => {
      set({ loading: true });
      const result = await invoke('some_command');
      set({ data: result, loading: false });
    },
  }))
);
```

---

## React Flow 12

### 为何选择 React Flow

1. **成熟度**: v12 已是第 6 个大版本, 社区超过 30k star
2. **内置交互**: 拖放节点、连线、缩放、平移、框选, 无需自建
3. **自定义渲染**: `nodeTypes`/`edgeTypes` 完全自定义外观
4. **性能**: 虚拟化渲染, 百节点级别流畅
5. **Tauri 兼容**: 纯 DOM 渲染, 无 Canvas/WebGL 冲突

### 在 imgcore 中的使用

```tsx
// components/pipeline/PipelineEditor.tsx
import { ReactFlow, Background, Controls, MiniMap } from '@xyflow/react';
import '@xyflow/react/dist/style.css';

const nodeTypes = { dagNode: DagNode };
const edgeTypes = { dagEdge: DagEdge };

export function PipelineEditor() {
  const { nodes, edges, onNodesChange, onEdgesChange, onConnect } = usePipelineStore();
  
  return (
    <ReactFlow
      nodes={nodes}
      edges={edges}
      nodeTypes={nodeTypes}
      edgeTypes={edgeTypes}
      onNodesChange={onNodesChange}
      onEdgesChange={onEdgesChange}
      onConnect={onConnect}
      fitView
      deleteKeyCode="Delete"
      multiSelectionKeyCode="Control"
    >
      <Background color="#333" gap={20} />
      <Controls />
      <MiniMap nodeColor="#4a9eff" />
    </ReactFlow>
  );
}
```

### 自定义节点与边

| 类型 | 文件 | 说明 |
|------|------|------|
| `DagNode` | `DagNode.tsx` | 显示算子名称/图标/启用开关/状态点/端口 |
| `DagEdge` | `DagEdge.tsx` | 带状态提示的自定义连线, 计算中显示流动动画 |

---

## 其他核心依赖

### @dnd-kit (拖放)

用于两个场景:

1. **PluginBrowser → PipelineEditor**: 从插件列表拖放算子到 DAG 画布
2. **OS 文件 → Filmstrip**: 从文件管理器拖放图片到应用

实现策略:

```
@dnd-kit core
├── DndContext → 包裹整个应用
├── useDraggable → PluginCard 可拖拽
└── useDroppable → PipelineEditor 可投放
```

### react-window (虚拟滚动)

用于 `ImageList` 组件, 处理数百至数千张缩略图:

```tsx
import { FixedSizeGrid } from 'react-window';

// 每行 4 张缩略图, 每张 60×60px, 间距 4px
<FixedSizeGrid
  columnCount={4}
  columnWidth={64}
  height={panelHeight}
  rowCount={Math.ceil(files.length / 4)}
  rowHeight={64}
  itemData={files}
>
  {ImageCard}
</FixedSizeGrid>
```

### Phosphor Icons

图标系统选择原则:

1. **线性风格**: 与 Fluent UI 的简洁美学匹配
2. **图标丰富**: 900+ 图标, 覆盖摄影/图像处理领域
3. **按需导入**: Tree-shakable, 最终包体积仅包含使用图标

```tsx
import { Sun, Camera, Sliders } from '@phosphor-icons/react';

<Sun size={16} />  // 曝光图标
<Camera size={16} />  // 输入图标
<Sliders size={16} />  // 调整图标
```

### culori (色彩处理)

前端侧的色彩转换工具, 用于 ColorPicker 等控件:

```ts
import { formatHex, parse, interpolate } from 'culori';

// HSL → RGB 转换
const rgb = culori.rgb({ h: 210, s: 0.5, l: 0.5 });
// 色板插值
const gradient = interpolate(['#000', '#fff']);
```

### AJV (Schema 校验)

校验后端返回的参数值与 JSON Schema 定义的一致性:

```ts
import Ajv from 'ajv';
const ajv = new Ajv();
const validate = ajv.compile(schema);
if (!validate(userValue)) {
  console.error(validate.errors);
}
```

---

## Tauri 2.2

### IPC 通信架构

```mermaid
sequenceDiagram
    participant React as React 组件
    participant Store as Zustand Store
    participant Hook as useTauriCommand
    participant IPC as Tauri IPC
    participant Rust as Rust 后端
    
    React->>Store: 调用 action
    Store->>Hook: execute()
    Hook->>IPC: invoke('command', args)
    IPC->>Rust: 序列化 JSON
    Rust->>Rust: 处理业务逻辑
    Rust-->>IPC: 返回结果
    IPC-->>Hook: 反序列化
    Hook-->>Store: setState(data)
    Store-->>React: 触发重渲染
    
    Note over Rust,Rust: 异步事件
    Rust-->>IPC: emit('event', payload)
    IPC-->>Hook: listen('event')
    Hook-->>Store: updateProgress(payload)
```

### 命令调用与事件订阅对比

| 模式 | 方向 | 适用场景 | 频率 |
|------|------|---------|------|
| `invoke` | 前端→后端 | 文件管理, 设置读写, 批处理启停 | 低频 (用户主动操作) |
| `emit`/`listen` | 后端→前端 | 批处理进度, 预览更新, 缩略图就绪 | 高频 (异步通知) |

---

## 依赖版本锁定策略

| 类别 | 锁定方式 | 说明 |
|------|---------|------|
| 核心 (React/Zustand) | `^` 允许 minor | 紧跟新特性 |
| 工具 (Vite/TypeScript) | `^` 允许 minor | 修复和安全更新 |
| UI 库 (Fluent UI) | `~` 锁定 minor | 避免 breaking change |
| 编辑器 (React Flow) | `~` 锁定 minor | 内部 API 可能变化 |
| 测试 (Vitest) | `^` 允许 minor | 新匹配器可用 |

---

## 目录结构速览

```
frontend/
├── index.html
├── vite.config.ts
├── tsconfig.json
├── package.json
├── src/
│   ├── main.tsx              # React 入口
│   ├── App.tsx               # 根组件
│   ├── styles/               # 设计系统
│   │   ├── tokens.css
│   │   ├── reset.css
│   │   └── global.css
│   ├── types/                # TypeScript 类型
│   │   ├── schema.ts
│   │   ├── widgets.ts
│   │   ├── commands.ts
│   │   ├── events.ts
│   │   ├── dag.ts
│   │   └── override.ts
│   ├── hooks/                # 自定义 Hooks
│   │   ├── useTauriCommand.ts
│   │   ├── useTauriEvent.ts
│   │   ├── useKeyboard.ts
│   │   ├── useContextMenu.ts
│   │   ├── useDebounce.ts
│   │   └── usePipeline.ts
│   ├── stores/               # Zustand Stores
│   │   ├── useAppStore.ts
│   │   ├── useFilmstripStore.ts
│   │   ├── usePluginStore.ts
│   │   ├── usePipelineStore.ts
│   │   ├── useOverrideStore.ts
│   │   ├── useBatchStore.ts
│   │   └── useSettingsStore.ts
│   ├── components/           # UI 组件
│   │   ├── widgets/          # 14 种 Widget
│   │   ├── buttons/
│   │   ├── layout/
│   │   ├── filmstrip/
│   │   ├── plugin/
│   │   ├── preview/
│   │   ├── pipeline/
│   │   ├── params/
│   │   ├── batch/
│   │   └── settings/
│   ├── views/                # 视图组装
│   │   ├── DevelopView.tsx
│   │   ├── LibraryView.tsx
│   │   ├── BatchView.tsx
│   │   └── SettingsView.tsx
│   └── utils/                # 工具函数
│       ├── schema.ts
│       ├── color.ts
│       └── format.ts
└── __tests__/
```

---

## 总结

imgcore 的技术栈选择遵循"充分利用 Web 生态, 保持桌面原生体验"的原则:

- **React 19** 提供最新的组件模型和性能优化
- **TypeScript 严格模式**确保前后端类型一致
- **Vite 6** 提供极速开发体验
- **Fluent UI v9** 提供高质量基础组件
- **Zustand 5** 轻量状态管理, 按领域拆分
- **React Flow 12** 成熟的 DAG 编辑器方案
- **Tauri 2.2** 作为高性能桌面壳层

整套技术栈经过验证, 在 Tauri WebView 环境中运行稳定, 包体积可控 (Gzip 约 200KB)。
