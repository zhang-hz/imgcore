# 组件树

本文档描述 imgcore 前端约 60 个组件的完整层级结构、职责分类和通信模式。

## 完整组件层级树

```mermaid
graph TB
    App["<b>App</b><br/>根组件: 布局框架 + 视图路由"]
    
    subgraph "Layout (6)"
        TitleBar["TitleBar<br/>44px 顶部标题栏"]
        StatusBar["StatusBar<br/>36px 底部状态栏"]
        Panel["Panel<br/>可折叠面板容器"]
        SplitPane["SplitPane<br/>可拖拽分割面板"]
        Toolbar["Toolbar<br/>通用工具栏"]
        Dialog["Dialog<br/>模态对话框"]
    end
    
    subgraph "Buttons & Indicators (5)"
        Button["Button<br/>6 种变体"]
        StatusDot["StatusDot<br/>5 种状态"]
        Badge["Badge<br/>计数徽章"]
        OverrideDot["OverrideDot<br/>3 种覆盖状态"]
        ProgressBar["ProgressBar<br/>进度指示"]
    end
    
    subgraph "Filmstrip (9)"
        SidebarHeader["SidebarHeader<br/>侧栏头部"]
        FilmstripToolbar["FilmstripToolbar<br/>导入/导出/分组"]
        SortBar["SortBar<br/>排序选择"]
        MultiSelectBar["MultiSelectBar<br/>多选操作栏"]
        ImageList["ImageList<br/>虚拟滚动容器"]
        ImageCard["ImageCard<br/>缩略图卡片"]
        FilterBar["FilterBar<br/>搜索/筛选栏"]
        EmptyState["EmptyState<br/>空状态提示"]
        GroupTree["GroupTree<br/>分组树"]
    end
    
    subgraph "Plugin (3)"
        PluginBrowser["PluginBrowser<br/>插件浏览器"]
        PluginSearch["PluginSearch<br/>插件搜索"]
        PluginCard["PluginCard<br/>可拖放卡片"]
    end
    
    subgraph "Preview (3)"
        PreviewToolbar["PreviewToolbar<br/>缩放/对比/叠加"]
        PreviewCanvas["PreviewCanvas<br/>图像画布"]
        InfoBar["InfoBar<br/>图像信息栏"]
    end
    
    subgraph "Pipeline (5)"
        PipelineEditor["PipelineEditor<br/>ReactFlow 容器"]
        DagNode["DagNode<br/>自定义节点"]
        DagEdge["DagEdge<br/>自定义边"]
        PipelineToolbar["PipelineToolbar<br/>撤销/布局/导入导出"]
        PipelineStatus["PipelineStatus<br/>执行状态"]
    end
    
    subgraph "Parameter Panel (6)"
        ContextBar["ContextBar<br/>覆盖层级栏"]
        PluginHeader["PluginHeader<br/>插件信息头"]
        ControlPanel["ControlPanel<br/>参数面板容器"]
        ParamSection["ParamSection<br/>参数分组"]
        ParamRow["ParamRow<br/>单行参数"]
        ExpressionEditor["ExpressionEditor<br/>表达式编辑器"]
    end
    
    subgraph "Widgets (14)"
        SliderWidget["SliderWidget<br/>滑块"]
        NumberWidget["NumberWidget<br/>数值"]
        EnumWidget["EnumWidget<br/>下拉"]
        BoolWidget["BoolWidget<br/>开关"]
        TextWidget["TextWidget<br/>文本"]
        FilePathInput["FilePathInput<br/>路径"]
        ColorPicker["ColorPicker<br/>拾色器"]
        CoordinateInput["CoordinateInput<br/>坐标/尺寸"]
        CurveWidget["CurveWidget<br/>色调曲线"]
        MaskHlsWidget["MaskHlsWidget<br/>HSL 蒙版"]
        LensfunWidget["LensfunWidget<br/>镜头校正"]
        RectangleWidget["RectangleWidget<br/>矩形选区"]
        BrushWidget["BrushWidget<br/>笔刷"]
        CustomWidget["CustomWidget<br/>插件自定义"]
    end
    
    subgraph "Batch (5)"
        BatchControls["BatchControls<br/>启停/清除按钮"]
        BatchQueue["BatchQueue<br/>队列视图"]
        BatchQueueRow["BatchQueueRow<br/>单行队列项"]
        BatchProgress["BatchProgress<br/>进度概览"]
        BatchLog["BatchLog<br/>日志面板"]
    end
    
    subgraph "Settings (5)"
        SettingsDialog["SettingsDialog<br/>设置对话框"]
        GeneralTab["GeneralTab<br/>通用设置"]
        BackendTab["BackendTab<br/>后端设置"]
        OutputTab["OutputTab<br/>输出设置"]
        AdvancedTab["AdvancedTab<br/>高级设置"]
    end
    
    subgraph "Views (4)"
        DevelopView["DevelopView<br/>三栏编辑视图"]
        LibraryView["LibraryView<br/>图库视图"]
        BatchView["BatchView<br/>批处理视图"]
        SettingsView["SettingsView<br/>设置视图"]
    end
    
    App --> DevelopView
    App --> LibraryView
    App --> BatchView
    App --> SettingsView
    
    DevelopView --> TitleBar
    DevelopView --> StatusBar
    DevelopView --> SplitPane
    
    SplitPane --> |Left|PluginBrowser
    SplitPane --> |Left|SidebarHeader
    SidebarHeader --> FilmstripToolbar
    SidebarHeader --> FilterBar
    SidebarHeader --> SortBar
    SidebarHeader --> MultiSelectBar
    SidebarHeader --> GroupTree
    SortBar --> ImageList
    ImageList --> ImageCard
    ImageList --> EmptyState
    
    SplitPane --> |Center|PipelineEditor
    PipelineEditor --> DagNode
    PipelineEditor --> DagEdge
    PipelineEditor --> PipelineToolbar
    PipelineEditor --> PipelineStatus
    
    SplitPane --> |Center|PreviewCanvas
    PreviewCanvas --> PreviewToolbar
    PreviewCanvas --> InfoBar
    
    SplitPane --> |Right|ContextBar
    ContextBar --> PluginHeader
    ContextBar --> ControlPanel
    ControlPanel --> ParamSection
    ParamSection --> ParamRow
    ParamRow --> SliderWidget
    ParamRow --> NumberWidget
    ParamRow --> EnumWidget
    ParamRow --> BoolWidget
    ParamRow --> CurveWidget
    ParamRow --> ColorPicker
    ParamRow --> ExpressionEditor
    
    PluginBrowser --> PluginSearch
    PluginBrowser --> PluginCard
    
    BatchView --> TitleBar
    BatchView --> StatusBar
    BatchView --> BatchControls
    BatchView --> BatchQueue
    BatchView --> BatchProgress
    BatchView --> BatchLog
    BatchQueue --> BatchQueueRow
    
    SettingsView --> SettingsDialog
    SettingsDialog --> GeneralTab
    SettingsDialog --> BackendTab
    SettingsDialog --> OutputTab
    SettingsDialog --> AdvancedTab
    
    LibraryView --> TitleBar
    LibraryView --> StatusBar
    LibraryView --> SidebarHeader
    LibraryView --> ImageList
    LibraryView --> GroupTree
```

## 组件分类统计

| 分类 | 组件数量 | 说明 |
|------|---------|------|
| Layout (布局框架) | 6 | App 骨架, 面板容器, 分割面板 |
| Buttons & Indicators (按钮指示器) | 5 | 通用按钮和状态指示组件 |
| Filmstrip (缩略图面板) | 9 | 左侧文件浏览, 选择, 分组 |
| Plugin (插件浏览) | 3 | 插件搜索和拖放 |
| Preview (预览区) | 3 | 图像画布和工具栏 |
| Pipeline (管线编辑器) | 5 | DAG 节点图核心 |
| Parameter Panel (参数面板) | 6 | 覆盖层级, 参数编辑 |
| Widgets (控件库) | 14 | Schema 驱动的参数控件 |
| Batch (批处理) | 5 | 批量队列, 进度, 日志 |
| Settings (设置) | 5 | 设置对话框和选项卡 |
| Views (视图组装) | 4 | 三大视图路由 |

**总计: ~63 个组件**

## 组件职责详细说明

### Layout 布局框架 (6)

| 组件 | 层级 | 职责 | 关键 Props |
|------|------|------|-----------|
| `App` | 根 | 包裹 Fluent UI 主题 Provider, 渲染标题栏/视图区域/状态栏 | 无 |
| `TitleBar` | 全局 | 44px 顶部栏: 图标/应用名/模式切换/窗口控制 | `activeMode`, `onModeChange` |
| `StatusBar` | 全局 | 36px 底部栏: 文件计数/处理状态/内存/缩放 | `fileCount`, `processing` |
| `Panel` | 通用 | 可折叠容器, 标题栏 + 折叠按钮 + 内容区 | `title`, `collapsed`, `onToggle` |
| `SplitPane` | 通用 | 两个子面板 + 拖拽分隔条, 支持 min/max 限制 | `left`, `right`, `defaultSize`, `minSize`, `maxSize` |
| `Toolbar` | 通用 | 水平工具栏容器, 子元素左/中/右对齐 | `children` |
| `Dialog` | 通用 | 模态对话框, Overlay + 内容 + 关闭按钮 | `open`, `onClose`, `title` |

### Buttons & Indicators 按钮指示器 (5)

| 组件 | 变体 | 关键 Props |
|------|------|-----------|
| `Button` | primary / subtle / danger / icon / small / warning | `variant`, `loading`, `disabled`, `fullWidth` |
| `StatusDot` | idle / loading / success / error / warning | `status`, `size` |
| `Badge` | default / success / warning / error / info | `label`, `variant`, `size` |
| `OverrideDot` | inherited / overridden / expression | `state`, `size`, `onClick` |
| `ProgressBar` | default / success / warning / error | `value`, `indeterminate`, `showLabel` |

### Filmstrip 缩略图面板 (9)

| 组件 | 职责 | 关键 Props |
|------|------|-----------|
| `SidebarHeader` | 面板标题 + 折叠/展开按钮 | `title`, `collapsed`, `onToggleCollapse` |
| `FilmstripToolbar` | 导入/导出/新建组操作按钮 | `onImport`, `onExport`, `onNewGroup` |
| `SortBar` | 排序方式切换 (名称/日期/大小) + 升降序 | `sortBy`, `sortOrder`, `onChange` |
| `MultiSelectBar` | 多选时显示选中计数 + 批量操作 | `count`, `onBatchProcess`, `onRate` |
| `ImageList` | react-window 虚拟滚动容器, 按 grid 布局渲染 ImageCard | `files`, `itemSize`, `onScroll` |
| `ImageCard` | 单张缩略图: 缩略图/选中框/覆盖点/状态点 | `file`, `thumbnail`, `selected`, `onSelect` |
| `FilterBar` | 搜索输入框 + 文件类型下拉过滤 | `query`, `fileTypeFilter`, `onQueryChange` |
| `EmptyState` | 无文件时的引导提示 + 导入按钮 | `onImport` |
| `GroupTree` | 按日期/标签分组的树形结构 | `groups`, `activeGroupId`, `onSelectGroup` |

### Plugin 插件浏览 (3)

| 组件 | 职责 | 关键 Props |
|------|------|-----------|
| `PluginBrowser` | 插件列表容器 + 搜索过滤 | `plugins`, `searchQuery`, `onSearchChange` |
| `PluginSearch` | 搜索输入框, 实时过滤插件列表 | `query`, `onQueryChange` |
| `PluginCard` | 插件卡片: 图标/名称/拖拽把手 | `plugin`, `inUse`, `onDragStart` |

### Preview 预览区 (3)

| 组件 | 职责 | 关键 Props |
|------|------|-----------|
| `PreviewToolbar` | 缩放控制/对比模式/叠加开关/全屏 | `zoom`, `compareMode`, `overlays`, `onZoomChange` |
| `PreviewCanvas` | 图像渲染画布, 支持缩放/平移/对比 | `imageId`, `zoom`, `pan`, `compareMode` |
| `InfoBar` | 图像元信息: 分辨率/文件大小/色彩空间/色深 | `imageInfo`, `histogram` |

### Pipeline 管线编辑器 (5)

| 组件 | 职责 | 关键 Props |
|------|------|-----------|
| `PipelineEditor` | ReactFlow 容器, 整合节点/边/背景/缩略图 | 从 usePipelineStore 读取状态 |
| `DagNode` | 自定义节点: 标题/端口/启用开关/状态点, 渲染算子信息 | `data: DagNodeData` |
| `DagEdge` | 自定义边: 连接线 + 计算中流动动画 | `data: DagEdgeData` |
| `PipelineToolbar` | 撤销/重做/自动布局/导入导出管线 JSON | `canUndo`, `canRedo`, `onUndo`, `onRedo` |
| `PipelineStatus` | 底部状态文字: "3 nodes, 2 edges \| Exec: 45ms" | `nodeCount`, `edgeCount`, `execTimeMs` |

### Parameter Panel 参数面板 (6)

| 组件 | 职责 | 关键 Props |
|------|------|-----------|
| `ContextBar` | 4 级覆盖层级切换按钮 + 各层级覆盖计数 | `levels`, `activeLevel`, `overrideCounts` |
| `PluginHeader` | 选中插件的图标/名称/简介/启用开关 | `plugin`, `enabled`, `onToggle` |
| `ControlPanel` | 可滚动参数容器, 遍历 ParamRowDef 渲染 ParamSection | `params`, `overrides`, `onParamChange` |
| `ParamSection` | 参数分组: 分组标题 + 折叠按钮 + 子参数 | `title`, `collapsed`, `onToggleCollapse` |
| `ParamRow` | 单行参数: 标签 + OverrideDot + Widget | `schema`, `value`, `overrideState`, `onChange` |
| `ExpressionEditor` | 表达式输入框 + 语法高亮 + 预览结果 | `value`, `onChange` |

### Widgets 控件库 (14)

详见 [控件体系](./widgets) 章节, 此处仅列表:

| 组件 | WidgetKind | 输入类型 | 适用算子示例 |
|------|-----------|---------|-------------|
| `SliderWidget` | slider | `number` + min/max | exposure.ev, levels.gamma |
| `NumberWidget` | number | `number` / `integer` | crop.x, crop.width |
| `EnumWidget` | enum | `string` + enum | output.format, color_space.from |
| `BoolWidget` | bool | `boolean` | crop.flip_h, crop.flip_v |
| `TextWidget` | (string) | `string` | metadata.tag |
| `FilePathInput` | path | `string` + widget:path | input.source, output.destination |
| `ColorPicker` | color | `array[3]` + widget:color | (未来色彩参数) |
| `CoordinateInput` | point/size | `array[2]` | crop.x/y, crop.w/h |
| `CurveWidget` | curve | `array` + widget:curve | tone_curve.curve_r/g/b |
| `MaskHlsWidget` | mask_hls | `object` + widget:mask_hls | HSL 蒙版 |
| `LensfunWidget` | lensfun | `object` + widget:lensfun | 镜头校正 |
| `RectangleWidget` | rectangle | `object` + widget:rectangle | 裁剪选区 |
| `BrushWidget` | brush | `object` + widget:brush | 局部调整 |
| `CustomWidget` | (custom) | 自定义 | 插件自定义控件 |

### Batch 批处理 (5)

| 组件 | 职责 | 关键 Props |
|------|------|-----------|
| `BatchControls` | 预设选择/输出目录/启动/取消/清除 | `selectedPresetId`, `outputDir`, `running` |
| `BatchQueue` | 队列列表容器, 遍历 BatchQueueItem | `queue`, `onRetry`, `onSkip` |
| `BatchQueueRow` | 单行: 文件名/状态/进度/耗时/重试 | `file`, `status`, `progress`, `onRetry` |
| `BatchProgress` | 总进度条 + 统计 (完成/总数/成功/失败) + 已用时间 | `total`, `done`, `success`, `failed` |
| `BatchLog` | 日志面板: 时间戳 + 文件名 + 操作 + 状态 | `entries`, `onClear` |

### Settings 设置 (5)

| 组件 | 职责 | 包含字段 |
|------|------|----------|
| `SettingsDialog` | 模态对话框 + Tab 导航 + 保存/取消/重置 | 4 个 Tab 容器 |
| `GeneralTab` | 通用设置: debounce/缓存/GPS 提供商 | `smart_debounce_ms`, `thumbnail_cache_mb`, `gps_provider` |
| `BackendTab` | 后端设置: RAW 引擎/线程数/内存 | `raw_engine`, `worker_threads`, `memory_budget` |
| `OutputTab` | 输出设置: 格式/目录/编码参数 | `default_output_format`, `jxl_effort`, `avif_quality` |
| `AdvancedTab` | 高级设置: API 密钥/插件目录 | `gps_api_keys`, `plugin_path` |

### Views 视图组装 (4)

| 组件 | 布局 | 组合的组件 |
|------|------|-----------|
| `DevelopView` | 三栏 (Filmstrip \| Pipeline+Preview \| ParameterPanel) | TitleBar, StatusBar, Filmstrip 全套, PipelineEditor, PreviewCanvas, ParameterPanel 全套 |
| `LibraryView` | 两栏 (Filmstrip \| 大图浏览) | TitleBar, StatusBar, Filmstrip 全套, ImageList (大尺寸) |
| `BatchView` | 两栏 (队列 \| 进度+日志) | TitleBar, StatusBar, BatchControls, BatchQueue, BatchProgress, BatchLog |
| `SettingsView` | 居中对话框 | SettingsDialog (4 Tabs) |

## 组件间通信模式

```mermaid
flowchart LR
    subgraph "通信模式"
        A["Props 下传<br/>父→子"]
        B["回调上抛<br/>子→父"]
        C["Zustand Store<br/>全局状态"]
        D["Tauri IPC<br/>前后端通信"]
        E["React Context<br/>主题/全局"]
    end
    
    subgraph "使用场景"
        F["SplitPane 传递左右面板"]
        G["ParamRow.onChange → 父组件"]
        H["所有 Store 消费者"]
        I["invoke + event"]
        J["Fluent UI ThemeProvider"]
    end
    
    A --- F
    B --- G
    C --- H
    D --- I
    E --- J
```

## 组件懒加载策略

为提高初始加载速度, 视图级组件使用 `React.lazy` 懒加载:

```tsx
// App.tsx
const DevelopView = React.lazy(() => import('@/views/DevelopView'));
const LibraryView = React.lazy(() => import('@/views/LibraryView'));
const BatchView = React.lazy(() => import('@/views/BatchView'));

function App() {
  const mode = useAppStore((s) => s.mode);
  
  return (
    <FluentProvider theme={imgcoreTheme}>
      <TitleBar />
      <Suspense fallback={<LoadingSpinner />}>
        {mode === 'develop' && <DevelopView />}
        {mode === 'library' && <LibraryView />}
        {mode === 'batch' && <BatchView />}
      </Suspense>
      <StatusBar />
    </FluentProvider>
  );
}
```

| 视图 | 包体积 (预估) | 加载时机 |
|------|--------------|---------|
| DevelopView | ~80KB | 初始加载 |
| LibraryView | ~40KB | 切换到 Library 模式 |
| BatchView | ~30KB | 切换到 Batch 模式 |
| SettingsDialog | ~20KB | 打开设置时动态加载 |

## 组件状态矩阵

| 组件 | Empty 空态 | Loading 加载态 | Error 错误态 | Normal 正常态 | Edge 边界态 |
|------|-----------|---------------|-------------|--------------|------------|
| ImageList | EmptyState 展示 | 灰色脉冲占位 | 破损图标覆盖 | 缩略图网格 | 无匹配结果提示 |
| PipelineEditor | "Drag plugins here" | - | 节点红色边框 | 节点+连线 | 选中/框选高亮 |
| PreviewCanvas | "Select image" | 脉冲动画 | "Failed to load" + 重试 | 图像显示 | 计算中左上角 spin |
| ParameterPanel | "Select node" | - | - | 参数控件 | 多选时 "--" 占位 |
| BatchQueue | "Add files" | 动态进度条 | 红色 + Retry | 绿色完成 | - |

## 组件层级设计原则

1. **单一职责**: 每个组件只做一件事, 如 `ImageCard` 只渲染一张缩略图
2. **组合优于继承**: 通过 Props 组合子组件, 而非继承基类
3. **状态提升**: 跨兄弟组件共享状态提升到 Zustand Store
4. **接口收敛**: Props 定义精简, 避免超过 8 个 Props
5. **无直接 API 调用**: 所有 invoke 通过 Store Action 调用, 组件不直接调用
6. **CSS Modules 隔离**: 每个组件独立样式文件, 避免命名冲突
