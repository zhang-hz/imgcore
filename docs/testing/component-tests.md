# 组件测试

> 本文档介绍 imgcore 前端的组件测试策略，涵盖 React Testing Library 的用法、Zustand Store 测试方法、Widget 组件验证和快照策略。

## 测试框架

imgcore 前端组件测试基于以下技术栈：

| 工具 | 版本 | 用途 |
|------|------|------|
| Vitest | 4.1 | 测试运行器（兼容 Vite 配置） |
| React Testing Library | 16.0 | 组件渲染与交互测试 |
| jsdom | 25.0 | DOM 环境模拟 |
| @fluentui/react-components | 9.56 | 主题 Provider |
| @testing-library/jest-dom | 6.6 | DOM 状态断言扩展 |

## 测试架构

```mermaid
flowchart TB
    subgraph TEST_FILE["测试文件"]
        DESCRIBE["describe 块<br/>组件/Store 名称"]
        IT["it 块<br/>行为描述"]
        SETUP["beforeEach<br/>状态重置"]
    end

    subgraph EXECUTION["执行流程"]
        RENDER["render / withFluent<br/>渲染组件"]
        ASSERT["expect + screen<br/>验证结果"]
        CLEANUP["自动 cleanup<br/>React 18 自动批处理"]
    end

    subgraph MOCK["Mock 层"]
        TAURI_MOCK["@tauri-apps mock<br/>invoke / listen"]
        FLUENT_PROVIDER["FluentProvider<br/>真实主题"]
    end

    DESCRIBE --> IT --> SETUP
    SETUP --> RENDER
    RENDER --> ASSERT
    ASSERT --> CLEANUP
    RENDER --> TAURI_MOCK
    RENDER --> FLUENT_PROVIDER
```

### withFluent 辅助函数

所有组件测试通过 `withFluent` 函数包裹 Fluent UI 主题 Provider，确保组件在真实的主题上下文中渲染：

```typescript
// 测试辅助：包裹 Fluent UI 主题
function withFluent(ui: React.ReactElement) {
  return render(<FluentProvider theme={webLightTheme}>{ui}</FluentProvider>);
}
```

这是必须的——Fluent UI 的组件（Button、Slider、Toggle 等）在缺少主题 Provider 时会抛出运行时错误。

## 组件测试清单

| 测试文件 | 组件 | 测试数量 | 验证重点 |
|---------|------|---------|---------|
| `App.test.tsx` | 根组件 App | 4 | 整体渲染、TitleBar、StatusBar、空状态 |
| `widgets.test.tsx` | SliderWidget, BoolWidget, EnumWidget, NumberWidget, TextWidget | 9 | 渲染 & 交互回调 |
| `stores.test.ts` | 6 个 Zustand Store | 22 | 状态转换、边界条件 |
| `components/FilmstripPanel.test.tsx` | FilmstripPanel | 4 | 缩略图网格、选择交互 |
| `components/PipelineEditor.test.tsx` | PipelineEditor | 3 | DAG 画布、节点操作 |

### App.test.tsx

测试根组件的整体渲染和布局结构：

```typescript
import { describe, it, expect, vi, beforeEach } from 'vitest';
import { render, screen } from '@testing-library/react';
import { FluentProvider, webLightTheme } from '@fluentui/react-components';
import { App } from '../App';

// Mock Tauri API（组件测试中最外层 Mock）
vi.mock('@tauri-apps/api/event', () => ({
  listen: vi.fn(() => Promise.resolve(() => {})),
}));
vi.mock('@tauri-apps/api/core', () => ({
  invoke: vi.fn(() => Promise.resolve([])),
}));

function withFluent(ui: React.ReactElement) {
  return render(<FluentProvider theme={webLightTheme}>{ui}</FluentProvider>);
}

describe('App', () => {
  beforeEach(() => { vi.clearAllMocks(); });

  it('渲染不崩溃', () => {
    expect(() => withFluent(<App />)).not.toThrow();
  });

  it('渲染 TitleBar 显示应用名称', () => {
    withFluent(<App />);
    expect(screen.getByText('imgcore')).toBeDefined();
  });

  it('渲染 StatusBar 显示模式', () => {
    withFluent(<App />);
    expect(screen.getByText('Mode: Edit')).toBeDefined();
    expect(screen.getByText('0 files')).toBeDefined();
  });

  it('默认渲染编辑布局的空状态', () => {
    withFluent(<App />);
    expect(screen.getByText('No images loaded')).toBeDefined();
    expect(screen.getByText('Select an image to preview')).toBeDefined();
  });
});
```

### Stores.test.ts

Store 测试不渲染组件，直接操作 Store 的 API。这是 imgcore 测试策略的重要设计——将状态逻辑与 UI 渲染解耦。

```typescript
import { describe, it, expect, beforeEach } from 'vitest';
import { useAppStore } from '../stores/useAppStore';
import { useFilmstripStore } from '../stores/useFilmstripStore';
import { usePipelineStore } from '../stores/usePipelineStore';
// ...

describe('useAppStore', () => {
  beforeEach(() => {
    useAppStore.setState({
      mode: 'edit', library: [], activeFileId: null, isDirty: false,
    });
  });

  it('应切换模式', () => {
    expect(useAppStore.getState().mode).toBe('edit');
    useAppStore.getState().toggleMode();
    expect(useAppStore.getState().mode).toBe('batch');
  });

  it('应添加和删除文件', () => {
    useAppStore.getState().addFiles([
      { id: '1', path: '/a.jpg', name: 'a.jpg', size: 0, mtime: 0 },
    ]);
    expect(useAppStore.getState().library.length).toBe(1);
    useAppStore.getState().removeFiles(['1']);
    expect(useAppStore.getState().library.length).toBe(0);
  });

  it('应设置脏标记', () => {
    expect(useAppStore.getState().isDirty).toBe(false);
    useAppStore.getState().setIsDirty(true);
    expect(useAppStore.getState().isDirty).toBe(true);
  });
});
```

**6 个 Store 测试覆盖的关键行为**：

| Store | 测试场景 | 验证 |
|-------|---------|------|
| `useAppStore` | 模式切换、文件添加/删除、activeFileId、dirty flag | 状态正确转换 |
| `useFilmstripStore` | 选择切换、缩略图设置、清空选择、排序切换 | 选择集管理 |
| `usePipelineStore` | 添加/删除节点、undo/redo、清空管线、参数更新 | 历史栈完整性 |
| `useSettingsStore` | 更新设置、重置为默认、批量更新 | 设置持久化 |
| `useOverrideStore` | 设置/删除 override、获取有效值、清空图片的所有 override | 四级覆盖决策 |
| `useBatchStore` | 创建 job、更新进度、添加日志、暂停/恢复、进度计算 | 批处理状态机 |

### Widgets.test.tsx

Widget 测试验证 14 种参数控件中的 5 种核心控件。每种 Widget 的测试模式一致：

1. **渲染验证**：label 和 value 是否正确显示
2. **交互验证**：用户操作是否触发了正确的 onChange 回调
3. **边界验证**：min/max、disabled、placeholder 等属性是否生效

```typescript
describe('SliderWidget', () => {
  it('渲染标签并调用 onChange', () => {
    const onChange = vi.fn();
    withFluent(
      <SliderWidget label="Exposure" value={0} min={-5} max={5} onChange={onChange} />,
    );
    expect(screen.getByText('Exposure')).toBeDefined();
  });

  it('显示当前值', () => {
    const onChange = vi.fn();
    withFluent(
      <SliderWidget label="Brightness" value={1.5} min={0} max={3} onChange={onChange} />,
    );
    const inputs = screen.getAllByDisplayValue('1.5');
    expect(inputs.length).toBe(2); // Slider + Number input
  });
});

describe('BoolWidget', () => {
  it('渲染并切换', () => {
    const onChange = vi.fn();
    withFluent(<BoolWidget label="Enable" value={false} onChange={onChange} />);
    expect(screen.getByText('Enable')).toBeDefined();
    const toggle = screen.getByRole('switch');
    fireEvent.click(toggle);
    expect(onChange).toHaveBeenCalledWith(true);
  });
});

describe('EnumWidget', () => {
  it('渲染所有选项', () => {
    const onChange = vi.fn();
    withFluent(
      <EnumWidget label="Blend" value="normal"
        options={['normal', 'multiply', 'screen']} onChange={onChange} />,
    );
    expect(screen.getByText('Blend')).toBeDefined();
    const select = screen.getByRole('combobox');
    expect(select).toBeDefined();
  });
});

describe('NumberWidget', () => {
  it('渲染带 min/max 边界的值', () => {
    const onChange = vi.fn();
    withFluent(
      <NumberWidget label="Opacity" value={75} min={0} max={100} onChange={onChange} />,
    );
    expect(screen.getByDisplayValue('75')).toBeDefined();
  });
});

describe('TextWidget', () => {
  it('渲染带占位符的值', () => {
    const onChange = vi.fn();
    withFluent(
      <TextWidget label="Label" value="" placeholder="Enter text" onChange={onChange} />,
    );
    expect(screen.getByPlaceholderText('Enter text')).toBeDefined();
  });
});
```

## 分支与条件渲染测试

imgcore 前端组件包含多种条件渲染逻辑，组件测试需要覆盖每种分支：

```mermaid
flowchart TB
    subgraph BRANCH["FilmstripPanel 条件渲染"]
        EMPTY["文件列表为空"] --> EMPTY_STATE["显示空状态提示<br/>'No images loaded'"]
        HAS_FILES["文件列表非空"] --> THUMBNAILS["渲染缩略图网格"]
    end

    subgraph BRANCH2["PreviewView 条件渲染"]
        NO_SELECTION["未选中文件"] --> EMPTY_PREVIEW["显示'Select an image'"]
        SELECTED["已选中文件"] --> SHOW_PREVIEW["渲染预览图像"]
        NO_PIPELINE["无 DAG"] --> RAW_PREVIEW["显示原始图像"]
        HAS_PIPELINE["有 DAG 管线"] --> PROCESSED["显示处理后预览"]
    end

    subgraph BRANCH3["ParameterPanel 条件渲染"]
        NO_NODE["未选中节点"] --> EMPTY_PANEL["显示'Select a node'"]
        NODE_SELECTED["节点已选中"] --> SHOW_PARAMS["渲染参数控件"]
        SCHEMA_ERROR["Schema 加载失败"] --> ERROR_STATE["显示错误提示"]
    end
```

测试示例——空状态与正常状态的切换：

```typescript
// FilmstripPanel.test.tsx
describe('FilmstripPanel', () => {
  beforeEach(() => {
    useAppStore.setState({ mode: 'edit', library: [], activeFileId: null, isDirty: false });
  });

  it('空状态显示提示', () => {
    withFluent(<FilmstripPanel />);
    expect(screen.getByText('No images loaded')).toBeDefined();
  });

  it('有文件时渲染缩略图', () => {
    useAppStore.getState().addFiles([
      { id: '1', path: '/a.jpg', name: 'a.jpg', size: 0, mtime: 0 },
    ]);
    useFilmstripStore.getState().setThumbnail('1', 'data:image/png;base64,abc');
    withFluent(<FilmstripPanel />);
    expect(screen.getByTestId('image-card-1')).toBeDefined();
  });
});
```

## 交互测试

React Testing Library 的交互测试遵循"从用户视角出发"的原则。用户不关心 state 的变化，只关心屏幕上元素的变化。

```typescript
// ✅ 用户视角：验证屏幕上的变化
it('切换按钮改变模式', async () => {
  withFluent(<App />);
  expect(screen.getByText('Mode: Edit')).toBeDefined();
  
  await userEvent.click(screen.getByTestId('switch-batch'));
  expect(screen.getByText('Mode: Batch')).toBeDefined();
  
  await userEvent.click(screen.getByTestId('switch-edit'));
  expect(screen.getByText('Mode: Edit')).toBeDefined();
});

// ❌ 实现视角：验证状态变化（应放在 Store 测试中）
it('切换按钮改变模式', () => {
  withFluent(<App />);
  // 不要直接检查 Store
  // expect(useAppStore.getState().mode).toBe('batch');
});
```

### 异步交互

由于 React 状态更新是异步的，需要 `waitFor` 或 `findBy*` 来等待异步渲染：

```typescript
it('异步加载后显示数据', async () => {
  // 使用 findBy 等待异步完成
  expect(await screen.findByText('Loaded')).toBeDefined();
  
  // 或者使用 waitFor 包裹断言
  await waitFor(() => {
    expect(screen.getByText('Loaded')).toBeDefined();
  });
});
```

## 快照策略

imgcore 明确不采用传统的 Jest snapshot 测试，原因如下：

### 为什么不用 snapshot？

1. **Fluent UI 主题膨胀**：FluentProvider 会注入大量 CSS 变量和主题 token，snapshot 文件动辄数千行
2. **无意义的变更**：Fluent UI 版本升级会改变 class name hash，导致 snapshot 大面积失效
3. **掩盖真实问题**：开发者看到 snapshot 变更时倾向于直接 `--updateSnapshot`，而不是审查变更内容
4. **React 18 并发模式**：渲染顺序在并发模式下不保证完全一致

### 替代策略：显式断言

```typescript
// ❌ 快照方式：不维护
expect(container).toMatchSnapshot();

// ✅ 显式断言：清晰说明验证的内容
expect(screen.getByRole('slider')).toBeDefined();
expect(screen.getByText('曝光')).toBeDefined();
expect(screen.getByDisplayValue('0')).toBeDefined();
```

| 场景 | 快照方式 | 显式断言方式 |
|------|---------|------------|
| 验证组件渲染 | `toMatchSnapshot()` | `getByText()`, `getByRole()` |
| 验证属性传递 | 间接在快照中 | `getByDisplayValue()`, `getByTestId()` |
| 验证条件渲染 | 两个快照 | `toBeVisible()`, `not.toBeInTheDocument()` |
| 验证样式 | 快照含 class | `toHaveStyle()`, `toHaveClass()` |

## 测试隔离

每个测试文件都通过 `beforeEach` 确保干净的起始状态：

```typescript
describe('useAppStore', () => {
  beforeEach(() => {
    // 重置到已知初始状态
    useAppStore.setState({
      mode: 'edit',
      library: [],
      activeFileId: null,
      isDirty: false,
    });
  });

  it('每个测试从干净的初始状态开始', () => {
    expect(useAppStore.getState().mode).toBe('edit');
    expect(useAppStore.getState().library).toEqual([]);
  });
});
```

Zustand Store 在 `import` 时已经有一个初始状态，但测试之间会互相污染。因此**每个测试套件必须显式重置所有受影响的 Store**。

## Mock 设计原则

前端测试中的 Mock 遵循"最小必要"原则：

```mermaid
flowchart LR
    subgraph REAL["真实实现（不 Mock）"]
        REACT["React 19"]
        FLUENT["Fluent UI 9"]
        ZUSTAND["Zustand 5"]
        IMMER["Immer 10"]
    end

    subgraph MOCKED["Mock 实现（必须 Mock）"]
        TAURI["@tauri-apps/api<br/>跨进程 IPC"]
        WINDOW["window.__xxx<br/>E2E 注入的全局变量"]
    end

    REACT -->|"不 Mock<br/>保留完整行为"| TEST["组件测试"]
    FLUENT -->|"不 Mock"| TEST
    ZUSTAND -->|"不 Mock"| TEST
    IMMER -->|"不 Mock"| TEST
    TAURI -->|"Mock 为 vi.fn()"| TEST
    WINDOW -->|"Mock 为 vi.fn()"| TEST
```

**三条 Mock 铁律**：

1. **不 Mock React 生态**：React、Fluent UI、Zustand、Immer 都是经过充分测试的库，Mock 它们只会降低测试的可信度
2. **Mock 跨进程边界**：@tauri-apps 的 invoke 和 listen 是跨进程 IPC，测试环境中不存在 WebView 和 Tauri Shell，必须 Mock
3. **Mock 全局副作用**：`window.__TEST_ADD_FILES` 这类仅供 E2E 使用的全局 hook 在单元测试中应 Mock

```typescript
// setup.ts — 全局 Mock 配置
vi.mock('@tauri-apps/api/core', () => ({
  invoke: vi.fn().mockResolvedValue([]),
}));

vi.mock('@tauri-apps/api/event', () => ({
  listen: vi.fn(() => Promise.resolve(() => {})),
}));
```

## CI 执行

组件测试在 CI 中通过以下命令运行：

```bash
# 运行全部前端测试
cd frontend && npx vitest run

# 运行带覆盖率报告的测试
cd frontend && npx vitest run --coverage

# 仅运行特定测试文件
cd frontend && npx vitest run src/__tests__/stores.test.ts

# Watch 模式（开发用）
cd frontend && npx vitest
```

CI 配置中的测试阶段：

```yaml
- name: Frontend tests
  run: |
    cd frontend
    npx vitest run --coverage
  env:
    CI: true
```

## 常见陷阱

1. **缺少 FluentProvider**：Fluent UI 组件在无 Provider 时报错，所有组件测试必须用 `withFluent()` 包裹
2. **未重置 Store**：测试间 Store 状态泄漏，导致断言假阴/假阳
3. **使用 `getByTestId` 过度**：优先使用 `getByRole`、`getByText`，测试应从用户视角出发
4. **异步断言遗漏 `await`**：`findBy*` 和 `waitFor` 必须 await，否则断言不会执行
5. **Mock 对象类型不匹配**：`vi.fn().mockResolvedValue([])` 返回类型需与真实接口一致

---

*"降级即错误"是 imgcore 测试的硬性原则。任何静默降级都被视为严重缺陷。*
