# 布局系统

本文档定义 imgcore 前端的布局架构: Edit/Batch/Library 三种视图模式、可拖拽分割面板、模式切换逻辑和响应式行为。

## 布局总览

```mermaid
graph TB
    subgraph "应用框架"
        TB["TitleBar<br/>44px"]
        MV["Main View<br/>flex: 1"]
        SB["StatusBar<br/>36px"]
    end
    
    subgraph "Edit 模式 (三栏)"
        FM["Filmstrip<br/>240px"]
        CP["Center Panel<br/>flex: 1"]
        PP["ParameterPanel<br/>280px"]
        
        subgraph "Center Panel"
            PL["PipelineEditor<br/>top 50%"]
            PV["PreviewCanvas<br/>bottom 50%"]
        end
    end
    
    subgraph "Batch 模式 (两栏)"
        Q["BatchQueue<br/>left"]
        D["BatchDetails<br/>right"]
        
        subgraph "BatchDetails"
            PR["BatchProgress"]
            LG["BatchLog"]
        end
    end
    
    subgraph "Library 模式 (一栏)"
        FM2["Filmstrip<br/>wide"]
        GV["GalleryView<br/>大图浏览"]
    end
    
    TB --> MV
    MV --> SB
    
    MV -->|develop| FM
    MV -->|develop| CP
    MV -->|develop| PP
    
    MV -->|batch| Q
    MV -->|batch| D
    
    MV -->|library| FM2
    MV -->|library| GV
```

### 布局尺寸表

| 视图模式 | 结构 | 面板 | 默认宽度 | 最小宽度 | 最大宽度 |
|---------|------|------|---------|---------|---------|
| Edit | 三栏 | Filmstrip | 240px | 180px | 400px |
| Edit | 三栏 | ParameterPanel | 280px | 240px | 400px |
| Edit | 三栏 | Pipeline/Preview (Center) | flex: 1 | 320px | - |
| Batch | 两栏 | BatchQueue | 50% | 300px | 70% |
| Batch | 两栏 | BatchDetails | flex: 1 | 300px | - |
| Library | 两栏 | Filmstrip | 280px | 200px | 400px |

---

## SplitPane 可拖拽分割面板

### 组件设计

```typescript
interface SplitPaneProps {
  /** 分割方向 */
  direction: 'horizontal' | 'vertical';
  /** 左/上方面板渲染函数 */
  primary: React.ReactNode;
  /** 右/下方面板渲染函数 */
  secondary: React.ReactNode;
  /** 初始像素宽度/高度 */
  defaultSize: number;
  /** 最小尺寸 (px) */
  minSize?: number;
  /** 最大尺寸 (px) */
  maxSize?: number;
  /** 默认折叠 */
  defaultCollapsed?: boolean;
  /** 折叠回调 */
  onCollapse?: (collapsed: boolean) => void;
}
```

### 拖拽交互

```mermaid
sequenceDiagram
    participant User as 用户
    participant SplitPane as SplitPane
    participant Store as useFilmstripStore
    
    User->>SplitPane: 鼠标按下拖拽条
    SplitPane->>SplitPane: 记录起始位置 + 面板尺寸
    SplitPane->>SplitPane: 添加 mousemove/mouseup 监听
    
    loop 拖拽过程
        SplitPane->>SplitPane: 计算新尺寸
        SplitPane->>SplitPane: 约束: minSize ≤ size ≤ maxSize
        SplitPane->>SplitPane: 更新面板宽度/高度 inline style
    end
    
    User->>SplitPane: 鼠标释放
    SplitPane->>SplitPane: 移除事件监听
    SplitPane->>SplitPane: 触发 onResize 回调 (如有)
```

### 实现细节

```tsx
// components/layout/SplitPane.tsx
export function SplitPane({ 
  direction, primary, secondary, 
  defaultSize, minSize = 200, maxSize = 600 
}: SplitPaneProps) {
  const [size, setSize] = useState(defaultSize);
  const [dragging, setDragging] = useState(false);
  const paneRef = useRef<HTMLDivElement>(null);
  
  const handleMouseDown = (e: React.MouseEvent) => {
    e.preventDefault();
    setDragging(true);
  };
  
  useEffect(() => {
    if (!dragging) return;
    
    const handleMouseMove = (e: MouseEvent) => {
      if (!paneRef.current) return;
      
      const rect = paneRef.current.getBoundingClientRect();
      let newSize: number;
      
      if (direction === 'horizontal') {
        newSize = e.clientX - rect.left;
      } else {
        newSize = e.clientY - rect.top;
      }
      
      setSize(Math.max(minSize, Math.min(maxSize, newSize)));
    };
    
    const handleMouseUp = () => setDragging(false);
    
    document.addEventListener('mousemove', handleMouseMove);
    document.addEventListener('mouseup', handleMouseUp);
    
    return () => {
      document.removeEventListener('mousemove', handleMouseMove);
      document.removeEventListener('mouseup', handleMouseUp);
    };
  }, [dragging, direction, minSize, maxSize]);
  
  return (
    <div className={styles.pane} ref={paneRef}>
      <div style={{ 
        width: direction === 'horizontal' ? size : '100%',
        height: direction === 'vertical' ? size : '100%',
        flexShrink: 0 
      }}>
        {primary}
      </div>
      <div
        className={`${styles.divider} ${styles[direction]}`}
        onMouseDown={handleMouseDown}
      />
      <div style={{ flex: 1, overflow: 'hidden' }}>
        {secondary}
      </div>
    </div>
  );
}
```

### 拖拽条视觉规格

| 属性 | 水平 | 垂直 |
|------|------|------|
| 宽度 | 4px | 100% |
| 高度 | 100% | 4px |
| 默认色 | `--clr-border-subtle` | `--clr-border-subtle` |
| 悬停色 | `--clr-accent` (透明度 0.3) | `--clr-accent` (透明度 0.3) |
| 光标 | `col-resize` | `row-resize` |

---

## 布局状态机

布局系统在不同操作阶段具有不同的状态, 使用有限状态机管理:

```mermaid
stateDiagram-v2
    [*] --> normal: 初始化 / 持久化恢复
    
    normal --> resizing: 拖拽分隔条
    resizing --> normal: 释放鼠标
    
    normal --> collapsed: 点击折叠按钮
    collapsed --> normal: 再次点击
    
    normal --> panel_mode: 模式切换
    panel_mode --> normal: 模式切换
    
    state normal {
        [*] --> idle: 面板就绪
        idle --> hover: 鼠标悬停在分隔条
        hover --> idle: 鼠标离开
    }
    
    state resizing {
        drag --> active: 拖拽超过 minSize
        drag --> snap: 拖拽到快照位置
    }
```

### 各状态的行为

| 状态 | 触发条件 | UI 表现 | 性能特征 |
|------|---------|---------|---------|
| **normal/idle** | 面板就绪 | 正常显示内容 | 无额外开销 |
| **normal/hover** | 鼠标悬停在分隔条 | 分隔条高亮 (accent 色) | CSS transition |
| **resizing/drag** | 拖拽分隔条 | 面板宽度实时变化 | requestAnimationFrame 同步 |
| **resizing/snap** | 到达对齐阈值 (≤20px) | 自动吸附到最近尺寸 | 单次 DOM 写入 |
| **collapsed** | 点击折叠按钮 | 面板收缩为 12px 窄条 | 触发子组件 unmount (性能优化) |
| **panel_mode** | 切换视图模式 | 整个视图切换 | React lazy 加载/卸载 |

### 面板拖拽与容差区

拖拽操作需要考虑以下边界情况:

| 边界条件 | 处理方式 |
|---------|---------|
| 拖拽到最小尺寸 | 分隔条不再移动, 面板显示 min-width |
| 快速拖拽越过最大尺寸 | 尺寸锁定在 maxSize, 不产生 overscroll |
| 双击分隔条 | 切换面板到"理想尺寸" (内容自适应) |
| 拖拽过程中触发快捷键 | 拖拽结束后再处理快捷键 |
| 窗口 resize | 按比例缩放各面板宽度 |

---

## Edit 模式 (三栏)

DevelopView 是 imgcore 的核心编辑视图, 采用经典的三栏布局。

### 布局结构

```ascii
┌──── TitleBar (44px) ────────────────────────────────────────────────┐
│ ┌─────────┐ ┌──────────────────────────────┐ ┌──────────┐          │
│ │         │ │                              │ │          │          │
│ │ Plugin  │ │   PipelineEditor (ReactFlow) │ │ Context  │          │
│ │ Browser │ │                              │ │ Bar      │          │
│ │ (可切换) │ ├──────────────────────────────┤ │          │          │
│ │         │ │                              │ │ Plugin   │          │
│ ├─────────┤ │   PreviewCanvas              │ │ Header   │          │
│ │         │ │                              │ │          │          │
│ │Filmstrip│ │                              │ │ Control  │          │
│ │ 缩略图  │ │                              │ │ Panel    │          │
│ │ 列表   │ │                              │ │ (可滚动) │          │
│ │         │ │                              │ │          │          │
│ │         │ │                              │ │          │          │
│ │240px    │ │     flex: 1                  │ │ 280px    │          │
│ └─────────┘ └──────────────────────────────┘ └──────────┘          │
├──── StatusBar (36px) ──────────────────────────────────────────────┤
```

### 面板职责

| 面板 | 默认宽度 | 组件 | 职责 |
|------|---------|------|------|
| 左侧 (Filmstrip) | 240px | Filmstrip 全套 | 文件浏览/选择/分组/搜索 |
| 中央 (Center) | flex: 1 | PipelineEditor + PreviewCanvas | DAG 管线编辑 + 图像预览 |
| 右侧 (ParameterPanel) | 280px | ContextBar + ControlPanel | 参数编辑/覆盖管理 |

### 中央面板分割

中央面板在垂直方向上分为两部分:

```
Central Pane (flex: 1, column)
├── PipelineEditor (height: 50%, 可拖拽调整)
│   └── ReactFlow: DagNode + DagEdge + MiniMap
├── Divider (4px, row-resize)
└── PreviewCanvas (flex: 1)
    └── Image display + Overlay
```

默认上下各 50%, 用户可拖拽分隔条调整比例。

---

## Batch 模式 (两栏)

### 布局结构

```ascii
┌──── TitleBar (44px) ────────────────────────────────────────────────┐
│ ┌──────────────────────────┐ ┌─────────────────────────────────────┐│
│ │                          │ │                                     ││
│ │  BatchControls           │ │  BatchProgress                     ││
│ │  ┌──────────────────┐    │ │  ┌─────────────────┐               ││
│ │  │ Preset Selector  │    │ │  │  Total Progress  │               ││
│ │  │ Output Directory │    │ │  │  24/100 done     │               ││
│ │  │ [Start] [Cancel] │    │ │  │  00:02:34        │               ││
│ │  └──────────────────┘    │ │  └─────────────────┘               ││
│ │                          │ │                                     ││
│ │  BatchQueue              │ │  BatchLog                          ││
│ │  ┌──────────────────┐    │ │  ┌─────────────────┐               ││
│ │  │ img001.raf ▶▶▶   │    │ │  │ [10:23:01] OK   │               ││
│ │  │ img002.raf ✅     │    │ │  │ [10:23:02] OK   │               ││
│ │  │ img003.raf ❌     │    │ │  │ [10:23:05] ERR  │               ││
│ │  │ img004.raf ⏳     │    │ │  └─────────────────┘               ││
│ │  └──────────────────┘    │ │                                     ││
│ │    50%                    │ │    flex: 1                          ││
│ └──────────────────────────┘ └─────────────────────────────────────┘│
├──── StatusBar (36px) ──────────────────────────────────────────────┤
```

### 面板职责

| 面板 | 默认宽度 | 组件 | 职责 |
|------|---------|------|------|
| 左侧 | 50% | BatchControls + BatchQueue | 批处理配置 + 文件队列 |
| 右侧 | flex: 1 | BatchProgress + BatchLog | 进度概览 + 日志 |

### 队列状态变化

```mermaid
stateDiagram-v2
    [*] --> pending: 添加文件到队列
    pending --> processing: 开始批处理
    processing --> success: 完成
    processing --> error: 失败
    error --> processing: 重试
    success --> [*]: 清除
    error --> [*]: 清除/跳过
```

---

## Library 模式 (一栏)

### 布局结构

```
┌──── TitleBar (44px) ────────────────────────────────────────────────┐
│ ┌────────────┐ ┌──────────────────────────────────────────────────┐│
│ │            │ │                                                  ││
│ │ Filmstrip  │ │  GalleryView (大图网格浏览)                      ││
│ │ (宽度加倍)  │ │                                                  ││
│ │            │ │   ┌─────┐ ┌─────┐ ┌─────┐ ┌─────┐               ││
│ │ 分组树     │ │   │     │ │     │ │     │ │     │               ││
│ │            │ │   │ img │ │ img │ │ img │ │ img │               ││
│ │ 缩略图列表  │ │   │     │ │     │ │     │ │     │               ││
│ │            │ │   └─────┘ └─────┘ └─────┘ └─────┘               ││
│ │ 280px      │ │               flex: 1                            ││
│ └────────────┘ └──────────────────────────────────────────────────┘│
├──── StatusBar (36px) ──────────────────────────────────────────────┤
```

Library 模式为纯浏览模式, 不包含 DAG 编辑和参数面板功能。

---

## 模式切换

### 三种模式

| 模式 | 枚举值 | 视图组件 | 用途 |
|------|--------|---------|------|
| Develop | `'develop'` | DevelopView | 核心编辑: 管线 + 预览 + 参数 |
| Library | `'library'` | LibraryView | 文件浏览和管理 |
| Batch | `'batch'` | BatchView | 批量处理 |

### 切换机制

```mermaid
sequenceDiagram
    participant User as 用户
    participant ModeTab as TitleBar ModeTab
    participant AppStore as useAppStore
    participant FlmStore as useFilmstripStore
    participant PlnStore as usePipelineStore
    participant BthStore as useBatchStore
    
    User->>ModeTab: 点击 "Batch"
    ModeTab->>AppStore: setMode('batch')
    AppStore->>AppStore: mode = 'batch'
    AppStore->>PlnStore: clearSelection()
    AppStore->>FlmStore: selectedIds → Batch 队列
    AppStore-->>React: 触发重渲染
    
    React->>React: mode → 'batch'
    React->>React: 隐藏 DevelopView
    React->>React: 显示 BatchView
    
    Note over BthStore: BatchView 挂载后:<br/>useEffect 初始化
    BthStore->>BthStore: 从 FlmStore 获取选定文件
```

### 切换动画

模式切换时, 旧视图淡出、新视图淡入:

```css
.view-enter {
  opacity: 0;
  transition: opacity 150ms ease-out;
}
.view-enter-active {
  opacity: 1;
}
.view-exit {
  opacity: 1;
  transition: opacity 100ms ease-out;
}
.view-exit-active {
  opacity: 0;
}
```

### 快捷键

| 快捷键 | 目标模式 |
|--------|---------|
| Ctrl+1 | Library |
| Ctrl+2 | Develop |
| Ctrl+3 | Batch |

---

## DevelopView 组件实现

```tsx
// views/DevelopView.tsx
export function DevelopView() {
  // 左侧面板折叠状态
  const [filmstripCollapsed, setFilmstripCollapsed] = useState(false);
  
  return (
    <div className={styles.developView}>
      <SplitPane
        direction="horizontal"
        primary={(
          <Panel
            title="Library"
            collapsed={filmstripCollapsed}
            onToggleCollapse={() => setFilmstripCollapsed(!filmstripCollapsed)}
          >
            <Filmstrip />
          </Panel>
        )}
        secondary={(
          <SplitPane
            direction="horizontal"
            primary={<CenterPane />}
            secondary={<ParameterPanel />}
            defaultSize={280}
            minSize={240}
            maxSize={400}
          />
        )}
        defaultSize={240}
        minSize={180}
        maxSize={400}
      />
    </div>
  );
}

function CenterPane() {
  return (
    <div className={styles.centerPane}>
      <PipelineEditor />
      <div className={styles.divider} />
      <PreviewCanvas />
    </div>
  );
}
```

---

## 响应式与边界行为

### 最小窗口尺寸

| 维度 | 最小值 | 低于最小值的表现 |
|------|--------|----------------|
| 窗口宽度 | 1024px | 触发布局坍缩 (Panel 自动折叠) |
| 窗口高度 | 600px | 预览画布缩放图标代替图像 |
| Panel 宽度 | minSize | 拖拽无法更小, 可折叠隐藏 |

### 折叠行为

每个面板支持折叠/展开, 折叠时显示窄条 (12px) + 图标, 悬停展开:

```
Collapsed:  │≡│  Pipeline+Preview  │≡│
Expanded:   │Filmstrip│  Pipeline+Preview  │ParamPanel│
```

### 键盘导航

| 快捷键 | 操作 |
|--------|------|
| Ctrl+B | 切换 Filmstrip 折叠 |
| Ctrl+\ | 切换 ParameterPanel 折叠 |
| Tab | 在面板间切换焦点 |
| Ctrl+Tab | 切换到下一个面板 |

---

## 滚动策略

| 面板 | 滚动行为 | 说明 |
|------|---------|------|
| Filmstrip ImageList | 垂直滚动 (虚拟滚动) | react-window FixedSizeGrid |
| ControlPanel | 垂直滚动 (overflow-y: auto) | 参数超过面板高度时滚动 |
| BatchLog | 垂直滚动 (自动滚到底部) | 新日志自动追加到末端 |
| PipelineEditor | 画布平移/缩放 (ReactFlow) | 不触发 DOM 滚动 |
| PreviewCanvas | 画布内平移 (pan) | 中键拖拽平移 |

```css
/* 参数面板滚动 */
.controlPanel {
  overflow-y: auto;
  overflow-x: hidden;
  flex: 1;
  min-height: 0;  /* flex 子项滚动需设置 min-height */
}
```

---

## 无障碍与键盘导航

布局系统的键盘导航遵循 WAI-ARIA 最佳实践:

### 面板间焦点管理

| 快捷键 | 操作 | 适用面板 |
|--------|------|---------|
| F6 | 移动到下一个面板 | 所有面板循环 |
| Shift+F6 | 移动到上一个面板 | 所有面板循环 |
| Ctrl+F6 | 激活面板中的第一个可聚焦元素 | 所有面板 |
| Tab | 在面板内部元素间移动 | 各面板内部 |
| Escape | 取消当前操作 / 关闭弹出面板 | 全局 |

### ARIA 属性

```tsx
// SplitPane 的无障碍属性
<div
  role="separator"
  aria-orientation={direction === 'horizontal' ? 'vertical' : 'horizontal'}
  aria-valuenow={size}
  aria-valuemin={minSize}
  aria-valuemax={maxSize}
  aria-label="Resize panel"
  tabIndex={0}
  onKeyDown={handleKeyDown}
  onMouseDown={handleMouseDown}
/>
```

| ARIA 属性 | 值 | 说明 |
|-----------|-----|------|
| `role="separator"` | - | 标识为可拖拽分隔条 |
| `aria-orientation` | `vertical` / `horizontal` | 拖拽方向 |
| `aria-valuenow` | 当前像素值 | 无障碍技术读屏 |
| `tabIndex={0}` | 0 | 键盘可聚焦 |

### 键盘调整面板宽度

当分隔条聚焦时, 使用键盘方向键调整:

| 按键 | 步长 | 行为 |
|------|------|------|
| ← / → (水平分割) | 10px | 逐像素调整 |
| ↑ / ↓ (垂直分割) | 10px | 逐像素调整 |
| Shift + ←/→ | 50px | 大步调整 |
| Home | - | 跳转到 minSize |
| End | - | 跳转到 maxSize |

---

## 窗口管理

### Tauri 窗口配置

```json
// tauri.conf.json — 窗口相关配置
{
  "app": {
    "windows": [
      {
        "title": "imgcore",
        "width": 1400,
        "height": 900,
        "minWidth": 1024,
        "minHeight": 600,
        "center": true,
        "decorations": true,
        "resizable": true,
        "dragDropEnabled": true
      }
    ]
  }
}
```

| 属性 | 值 | 说明 |
|------|-----|------|
| 默认尺寸 | 1400×900 | 适配三栏布局的最小舒适宽度 |
| 最小尺寸 | 1024×600 | 确保所有面板可读 |
| 居中 | true | 首次启动窗口居中 |
| 原生装饰 | true | 使用 OS 原生窗口边框 |

### 窗口状态保存

窗口的位置和尺寸在关闭时自动保存, 下次启动恢复:

```typescript
// 使用 Tauri window API 保存窗口状态
import { getCurrentWindow } from '@tauri-apps/api/window';

async function saveWindowState() {
  const win = getCurrentWindow();
  const { x, y } = await win.outerPosition();
  const { width, height } = await win.outerSize();
  const maximized = await win.isMaximized();
  
  localStorage.setItem('imgcore:window', JSON.stringify({
    x, y, width, height, maximized
  }));
}

// 应用启动时恢复
async function restoreWindowState() {
  try {
    const saved = localStorage.getItem('imgcore:window');
    if (!saved) return;
    
    const state = JSON.parse(saved);
    const win = getCurrentWindow();
    
    if (state.maximized) {
      await win.maximize();
    } else {
      await win.setSize(new LogicalSize(state.width, state.height));
      await win.setPosition(new LogicalPosition(state.x, state.y));
    }
  } catch {
    // 静默失败, 使用默认窗口状态
  }
}
```

---

## 布局状态持久化

布局状态 (各面板宽度、折叠状态) 保存在 `localStorage` 中, 应用启动时恢复:

```typescript
// hooks/useLayoutPersist.ts
const LAYOUT_KEY = 'imgcore:layout';

interface LayoutState {
  filmstripWidth: number;
  paramPanelWidth: number;
  centerSplitRatio: number;   // Pipeline/Preview 分割比例 0-1
  filmstripCollapsed: boolean;
  paramPanelCollapsed: boolean;
}

export function useLayoutPersist() {
  const [layout, setLayout] = useState<LayoutState>(() => {
    try {
      const saved = localStorage.getItem(LAYOUT_KEY);
      return saved ? JSON.parse(saved) : defaultLayout;
    } catch {
      return defaultLayout;
    }
  });
  
  // 变化时自动保存 (debounce 1s)
  const debouncedSave = useDebounce(
    (state: LayoutState) => localStorage.setItem(LAYOUT_KEY, JSON.stringify(state)),
    1000
  );
  
  useEffect(() => { debouncedSave(layout); }, [layout]);
  
  return { layout, setLayout };
}
```
