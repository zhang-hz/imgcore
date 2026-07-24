# imgcore SP4: Web Frontend + Node Editor — 设计规格

> **版本**: 1.0  
> **状态**: 设计确认  
> **最后更新**: 2026-07-24  
> **技术栈**: Tauri v2 + React 19 + TypeScript + Vite + @fluentui/react-components v9 + Zustand v5 + @xyflow/react (React Flow) v12  
> **后端对齐**: `crates/imgcore-tui` — 22 个 Tauri Commands + 6 个 Events  
> **参考设计**: `/tmp/design_review/FRONTEND_ARCHITECTURE.md`

---

## 目录

1. [架构概览](#1-架构概览)
2. [项目结构](#2-项目结构)
3. [布局系统](#3-布局系统)
4. [TitleBar 详细设计](#4-titlebar-详细设计)
5. [StatusBar 详细设计](#5-statusbar-详细设计)
6. [Filmstrip 详细设计](#6-filmstrip-详细设计)
7. [Plugin Browser 详细设计](#7-plugin-browser-详细设计)
8. [Preview 详细设计](#8-preview-详细设计)
9. [Pipeline Editor 详细设计](#9-pipeline-editor-详细设计)
10. [Plugin Parameter Panel 详细设计](#10-plugin-parameter-panel-详细设计)
11. [四级覆盖系统 (Override System)](#11-四级覆盖系统-override-system)
12. [Schema → Widget 动态映射](#12-schema--widget-动态映射)
13. [SettingsDialog 详细设计](#13-settingsdialog-详细设计)
14. [BatchMode 详细设计](#14-batchmode-详细设计)
15. [Zustand 状态管理](#15-zustand-状态管理)
16. [Tauri 通信层](#16-tauri-通信层)
17. [键盘快捷键](#17-键盘快捷键)
18. [数据流](#18-数据流)
19. [未实现（未来设计）](#19-未实现未来设计)

---

## 1. 架构概览

### 1.1 三层进程架构

```
┌────────────────────────────────────────────────────────────────────┐
│                    GUI 进程 (Tauri v2)                               │
│  ┌─ WebView (React 19) ──────────────────────────────────────────┐  │
│  │  FluentProvider(webDarkTheme)                                  │  │
│  │    └─ App                                                      │  │
│  │         ├─ TitleBar (44px)                                     │  │
│  │         ├─ ModeSwitch (Edit ↔ Batch)                           │  │
│  │         │   ├─ EditMode  ── 3-column MainLayout                │  │
│  │         │   └─ BatchMode ── 2-column BatchLayout               │  │
│  │         ├─ StatusBar (36px)                                    │  │
│  │         └─ Modals (SettingsDialog, ConfirmDialog)              │  │
│  │  通信: invoke("cmd", args) / listen("event", handler)          │  │
│  └────────────────────────────────────────────────────────────────┘  │
│  ┌─ Tauri Rust 层 ───────────────────────────────────────────────┐  │
│  │  Commands: 22 个 #[tauri::command] (文件/管线/批处理/设置)      │  │
│  │  Events: 6 个 (BatchProgress, PreviewUpdated, 等)              │  │
│  └────────────────────────────────────────────────────────────────┘  │
└────────────────────────────────────────────────────────────────────┘
```

### 1.2 技术栈版本

| 层级 | 组件 | 版本 | 职责 |
|------|------|------|------|
| 桌面壳 | Tauri | v2 | 窗口管理, 原生对话框, Rust 桥接 |
| 前端框架 | React | 19 | 组件化 UI, Hooks |
| UI 组件库 | @fluentui/react-components | v9 | Fluent 2 Design System 控件 |
| 状态管理 | Zustand | v5 | 7 个独立 Store |
| DAG 编辑器 | @xyflow/react (React Flow) | v12 | 节点图形编辑器 |
| 构建工具 | Vite | latest | 开发服务器 + 构建 |
| Tauri API | @tauri-apps/api | v2 | invoke() / listen() |

### 1.3 设计原则

- **Schema 驱动**: 所有插件参数面板从后端 `OpDescriptor.schema_json` 动态生成，前端不做硬编码
- **四级覆盖**: Template → Group → Image → Manual 参数继承与覆盖体系
- **双模式**: EditMode（单张编辑）与 BatchMode（批量处理）通过 ModeSwitch 切换
- **状态覆盖**: 每个组件覆盖空态、加载态、正常态、错误态

---

## 2. 项目结构

```
frontend/                                # SP4 新建
├── dist/                                # Vite 构建输出 (tauri.conf.json 指向)
├── src/
│   ├── main.tsx                         # React 入口
│   ├── App.tsx                          # 根组件: FluentProvider + ModeSwitch
│   ├── types/
│   │   ├── schema.ts                    # JSON Schema 类型定义
│   │   ├── operator.ts                  # OpDescriptor, OpCategory
│   │   ├── pipeline.ts                  # DAG 节点/边类型
│   │   └── events.ts                    # Tauri Event 类型
│   ├── stores/
│   │   ├── useAppStore.ts              # 应用全局状态 (loading, backendStatus)
│   │   ├── useFilmstripStore.ts        # 文件列表/选中/分组
│   │   ├── usePluginStore.ts           # 算子列表/Schema缓存
│   │   ├── usePipelineStore.ts         # DAG 管线定义/执行状态
│   │   ├── useOverrideStore.ts         # 四级覆盖层级/值
│   │   ├── useBatchStore.ts            # 批量队列/进度
│   │   └── useSettingsStore.ts         # 应用设置
│   ├── hooks/
│   │   ├── useTauriCommands.ts         # invoke 封装
│   │   ├── useTauriEvents.ts           # listen 封装
│   │   └── useSchemaWidget.ts          # Schema → Widget 映射逻辑
│   ├── components/
│   │   ├── layout/
│   │   │   ├── TitleBar.tsx             # 标题栏 + ModeSwitch
│   │   │   ├── StatusBar.tsx            # 状态栏
│   │   │   ├── EditLayout.tsx           # EditMode 三栏布局
│   │   │   └── BatchLayout.tsx          # BatchMode 两栏布局
│   │   ├── filmstrip/
│   │   │   ├── FilmstripPanel.tsx       # 缩略图面板容器
│   │   │   ├── FilmstripToolbar.tsx     # Import/Clear/ToBatch
│   │   │   ├── SortBar.tsx             # Sort + S/M/L
│   │   │   ├── MultiSelectBar.tsx      # 多选状态栏
│   │   │   ├── ImageCard.tsx           # 单张缩略图卡片
│   │   │   ├── FilterBar.tsx           # 筛选 + Filter Chips
│   │   │   └── EmptyState.tsx          # 空态占位
│   │   ├── plugin-browser/
│   │   │   ├── PluginBrowser.tsx        # 插件目录容器
│   │   │   ├── PluginCard.tsx           # 插件卡片 (可拖拽)
│   │   │   └── PluginSearch.tsx         # 搜索 + 分类筛选
│   │   ├── preview/
│   │   │   ├── PreviewView.tsx          # 预览容器
│   │   │   └── PreviewToolbar.tsx       # 缩放/BeforeAfter/Fit
│   │   ├── pipeline/
│   │   │   ├── PipelineEditor.tsx       # React Flow 画布
│   │   │   ├── PipelineToolbar.tsx      # Add/Execute/Fit
│   │   │   ├── DagNode.tsx              # 自定义节点
│   │   │   └── DagMinimap.tsx           # 小地图
│   │   ├── panel/
│   │   │   ├── ParameterPanel.tsx       # 参数面板容器
│   │   │   ├── ContextBar.tsx           # 四级覆盖层级切换
│   │   │   ├── PluginHeader.tsx         # 插件信息头部
│   │   │   ├── ControlPanel.tsx         # Schema 驱动参数区
│   │   │   ├── ParamSection.tsx         # 参数分区 (卡/折叠)
│   │   │   ├── ParamRow.tsx             # 单行参数 (Label+控件+OverrideDot)
│   │   │   └── OverrideDot.tsx          # 覆盖状态圆点
│   │   ├── widgets/
│   │   │   ├── SliderWidget.tsx         # number + min/max → Slider
│   │   │   ├── NumberWidget.tsx         # integer → SpinButton
│   │   │   ├── EnumWidget.tsx           # string + enum → Dropdown
│   │   │   ├── BoolWidget.tsx           # boolean → Switch
│   │   │   ├── TextWidget.tsx           # string → TextInput
│   │   │   └── CurveWidget.tsx          # array → Curve 编辑器
│   │   ├── batch/
│   │   │   ├── BatchQueue.tsx           # 批量队列列表
│   │   │   ├── BatchQueueRow.tsx        # 单行 (缩略图+进度+状态)
│   │   │   ├── BatchProgress.tsx        # 总体进度条
│   │   │   ├── BatchControls.tsx        # Start/Pause/Retry
│   │   │   └── BatchLog.tsx             # 处理日志
│   │   ├── settings/
│   │   │   ├── SettingsDialog.tsx        # 设置对话框
│   │   │   ├── GeneralTab.tsx
│   │   │   ├── BackendTab.tsx
│   │   │   ├── OutputTab.tsx
│   │   │   └── AdvancedTab.tsx
│   │   └── common/
│   │       ├── OverrideDot.tsx
│   │       ├── StatusDot.tsx
│   │       ├── ConfirmDialog.tsx
│   │       └── Spinner.tsx
│   ├── utils/
│   │   ├── schema-to-widget.ts          # JSON Schema → 控件映射
│   │   └── format.ts                    # 格式化工具
│   └── styles/
│       ├── theme.ts                     # Fluent 2 主题令牌覆盖
│       └── dag.css                      # React Flow 自定义样式
├── index.html
├── package.json
├── tsconfig.json
└── vite.config.ts
```

---

## 3. 布局系统

### 3.1 ModeSwitch 双模式

TitleBar 居中位置放置分段按钮 `✏️ Edit | ⚡ Batch`，Zustand `useAppStore.mode` 控制切换。

### 3.2 EditMode 三栏布局

```
┌────────────────────┬──────────────────────┬──────────────────────┐
│ 📁 FILMSTRIP       │ 👁 PREVIEW           │ ⚙ PARAMETERS         │
│ (flex: 3)          │ (flex: 3)            │ ── Exposure ──       │
│ ──── toolbar ────  │                      │ ContextBar           │
│ Import/Clear/ToB   │  ┌──────────────┐    │ [Template][Group]    │
│ Sort:Name▾ S M L   │  │  Canvas      │    │ [Image●][Manual]     │
│ 📋 3 selected      │  │  (Tauri      │    ├─────────────────────┤
│ ┌──────────────┐   │  │  invoke      │    │ EV: [+0.7] ● ✎      │
│ │ 🖼 DSC_0034  │   │  │  preview)    │    │ Highlights: ═══○══  │
│ │ 🖼 DSC_0035  │   │  └──────────────┘    │ Contrast: [Medium▾] │
│ └──────────────┘   │  − 100% + Fit B/A    │ Blend: [Normal ▾]   │
│ Filter... [All▾]   │  ISO 400 · f/2.8     ├─────────────────────┤
│════════════════════│═══════════════════════│ Apply │ Reset       │
│ 🔌 PLUGINS         │ 🔀 PIPELINE          │                     │
│ Search... [Cat▾]   │ +Add Node ▶Execute   │                     │
│ ☀️ Exposure  Adj   │ ┌─ React Flow ──┐    │                     │
│ 🔩 Transform  Adj  │ │ 📷→☀️→💾    │    │                     │
│ 🎨 Colorspace Col  │ │ Nodes:3 ✅    │    │                     │
│ :                   │ └────────────────┘   │                     │
├────────────────────┴──────────────────────┴──────────────────────┤
│ Ready │ Edit Mode │ DSC_0034.ARW          🟢 Connected │ 12 files│
└──────────────────────────────────────────────────────────────────┘
```

| 区域 | 宽度 | 内容 |
|------|------|------|
| 左栏 | 280px (min 200px) | Filmstrip (flex: 3) + Plugin Browser (flex: 2) |
| 中栏 | flex (min 300px) | Preview (flex: 3) + Pipeline Editor (flex: 2) |
| 右栏 | 340px (min 280px) | Plugin Parameter Panel (flex: 1) |
| 分割线 | 4px | 可拖拽 GridSplitter |

### 3.3 BatchMode 两栏布局

```
┌────────────────────────────────┬──────────────────────────────────┐
│ ⚡ BATCH QUEUE                 │ ⚙ BATCH PROCESSING               │
│ ▶ Start All  ■ Cancel         │ Apply Pipeline: [Current DAG ▾]  │
│                                │ Overall Progress: ████░░ 16%    │
│ 🖼 DSC_0035.CR3  ████░░ 72%  │ ETA: ~02:15 │ 3.2 img/min      │
│ 🖼 DSC_0034.ARW  ⏳ Queued     │ ▶ Start  ■ Pause  ↻ Retry      │
│ 🖼 DSC_0036.JPG  ⏳ Queued     ├──────────────────────────────────┤
│ 🖼 DSC_0038.CR3  ⏳ Queued     │ LOG                              │
│ 🖼 DSC_0032.CR3  ✅ Complete  │ [12:34] ▶ Batch started         │
│ 🖼 DSC_0037.TIFF ❌ Failed     │ [12:35] ✓ DSC_0032 complete     │
│                                │ [12:35] ✗ DSC_0037 decode err   │
├────────────────────────────────┴──────────────────────────────────┤
│ Total: 6 │ ✅ 1 │ ⏳ 4 │ ❌ 1 │ ⏱ 00:12:45                      │
└──────────────────────────────────────────────────────────────────┘
```

| 区域 | 宽度 | 内容 |
|------|------|------|
| 左栏 | 280px (与 EditMode 左栏等宽) | 批量队列 (缩略图+进度条+状态) + 统计栏 |
| 右栏 | flex | 预设选择 + 总体进度 + 控制按钮 + 日志 |

---

## 4. TitleBar 详细设计

**高度**: 44px, 可拖拽区域 (-webkit-app-region: drag)

**布局**: `flex; justify-content: space-between`

```
┌─ 📷 imgcore ──── [✏️ Edit | ⚡ Batch] ──── 🌙 ⚙️ ─ □ ✕ ─┐
```

| 区域 | 内容 | 说明 |
|------|------|------|
| 左侧 | 📷 图标 + "imgcore" 标题 | font-weight 600, 14px |
| 中部 | ModeSwitch 分段按钮 | `background: #0d0d1a; border-radius: 5px`, 两个按钮, 选中的高亮 |
| 右侧 | 🌙 主题切换 · ⚙️ 设置 · ─ □ ✕ 窗口控制 | 14px, #667788 |

---

## 5. StatusBar 详细设计

**高度**: 36px

**布局**: `flex; justify-content: space-between`

| 区域 | 内容 |
|------|------|
| 左侧 | "Ready" · Mode 指示 · 当前文件名 |
| 右侧 | 🟢 后端状态指示灯 · 文件计数 |

---

## 6. Filmstrip 详细设计

### 6.1 组件层级

```
<FilmstripPanel>
  <SidebarHeader />        — "📁 CANDIDATE FILES" + 文件计数
  <FilmstripToolbar />     — Import / Clear / To Batch
  <SortBar />              — Sort:Name▾ + Size:S M L
  <MultiSelectBar />       — 条件显示 (≥2选中): 📋 N selected + Group/ToBatch/Clear
  <ImageList>              — 可切换 列表/网格 视图
    <ImageCard /> (×N)     — 缩略图 + 元数据 + Group Badge
  </ImageList>
  <FilterBar />            — Filter Chips + 文本搜索 + 格式筛选
  <EmptyState />           — 空态占位 (files.length === 0)
</FilmstripPanel>
```

### 6.2 缩略图展示

**列表视图 (默认)**: 水平布局 `[44×30 缩略图] [文件名 | 分辨率·ISO] [文件大小] [Group Badge]`

**网格视图**: 两列缩略图网格，仅显示文件名标签

切换方式: SortBar 的 S/M/L 按钮区域扩展为 S/M/L + Grid/List

### 6.3 ImageCard 状态

| 状态 | 边框 | 背景 |
|------|------|------|
| default | transparent | transparent |
| hover | transparent | #16213e |
| single-selected | 1px solid #4a6fa5 | rgba(74,111,165,0.06) |
| multi-selected | 1px dashed #4a6fa5 | rgba(74,111,165,0.03) |

### 6.4 分组 (Group) 融入列表

- 每个 ImageCard 显示 Group Badge（彩色标签圆角矩形）
- 顶部 Filter Chips：`All (12)` `High ISO (2) ✕` `Portrait (1)`
- 排序下拉增加 `Group` 选项，选中后列表按组分隔线展示
- 点击 Badge 或 Chip 切换分组筛选
- 右键菜单: "Add to Group → [High ISO, Night, + New Group]"

### 6.5 右键上下文菜单

```
Open in Explorer
Copy Path
───────────────
Select All       Ctrl+A
Clear Selection  Esc
Invert Selection
───────────────
Add to Group → [High ISO] [+ New Group]
Send to Batch
───────────────
Remove           Del
```

---

## 7. Plugin Browser 详细设计

### 7.1 组件层级

```
<PluginBrowser>
  <PluginHeader />         — "🔌 PLUGINS" + "14 available"
  <PluginSearch />         — 文本搜索 + 分类下拉筛选
  <PluginList>             — 可滚动插件卡片列表
    <PluginCard /> (×N)    — 图标 + 名称/版本 + 分类标签 + 描述
  </PluginList>
</PluginBrowser>
```

### 7.2 PluginCard 设计

宽度填充父容器，高度约 38px，内容布局:

```
[26×26 图标] [名称 v1.0] [分类标签]  ← flex 第一行
            [描述文字，单行省略]      ← flex 第二行
```

- **交互**: 点击选中 → 参数面板更新；拖拽 → DAG 添加节点
- **拖拽**: `draggable="true"`, `onDragStart` 传递 `pluginId`, DAG 画布 `onDrop` 创建节点
- **分类标签颜色**: 按 OpCategory 区分 (Input=蓝, Filter=绿, Color=靛, Geometry=黄, Metadata=灰, Output=翠)

---

## 8. Preview 详细设计

### 8.1 组件层级

```
<PreviewView>
  <PreviewToolbar />       — "👁 PREVIEW" + 缩放控制 − 100% + Fit Before/After
  <PreviewCanvas />        — Tauri invoke('decode_preview') → base64 → <img>
  <PreviewInfoBar />       — EXIF: ISO · f/ · 1/125s · 50mm   Colorspace · bit
</PreviewView>
```

### 8.2 缩放控制

| 操作 | 行为 |
|------|------|
| − / + | 缩放步进 25% |
| 100% | 重置为 1:1 |
| ⊞ Fit | 自适应窗口大小 |
| ⟳ Before/After | 切换处理前后对比 (分割线) |
| Ctrl+滚轮 | 鼠标位置为中心缩放 |

### 8.3 图像加载

```
invoke('decode_preview', { path, pipelineId, zoom })
  → 返回 { data: base64, width, height }
  → <img> 渲染
```

---

## 9. Pipeline Editor 详细设计

### 9.1 组件层级

```
<PipelineEditor>
  <PipelineToolbar />      — "🔀 PIPELINE" + Add Node · Execute · Fit
  <ReactFlow>              — @xyflow/react 画布
    <DagNode /> (×N)       — 自定义节点 (输入/处理/输出)
    <DagEdge /> (×N)       — 自定义连线
    <DagMinimap />         — 小地图
  </ReactFlow>
  <PipelineStatus />       — Nodes:3 ✅ Valid   Ctrl+Scroll Zoom
</PipelineEditor>
```

### 9.2 节点类型

| 类型 | 颜色 | 图标 | 用途 |
|------|------|------|------|
| Input | 蓝色 `#1a3a6a` | 📷 | image.input |
| Filter/Transform | 深色渐变 | ☀️🔩🎚️ | exposure, contrast, levels 等 |
| Color | 靛蓝 | 🌡️🎨 | white_balance, color_space |
| Geometry | 暗金 | ✂️ | crop_rotate_flip |
| Metadata | 灰色 | 🏷️ | metadata |
| Output | 翠绿 | 💾 | image.output |

### 9.3 React Flow 配置

- **节点拖拽**: 从 Plugin Browser 拖入创建
- **连线**: 锚点 (handles) 在节点顶部(输入)/底部(输出)
- **多选**: Shift+Click / 框选 (React Flow 内置)
- **右键菜单**: 删除节点/断开连线/复制参数
- **Minimap**: 右上角, 60×40px, 显示节点位置

---

## 10. Plugin Parameter Panel 详细设计

### 10.1 组件层级

```
<ParameterPanel>
  <nodeSelected ? (
    <>
      <ContextBar />             — 四级覆盖层级切换
      <PluginHeader />           — 插件图标/名称/版本/标签
      <ControlPanel>             — Schema 驱动参数区
        <ParamSection /> (×N)    — Card | CollapsibleCard
          <ParamRow /> (×N)      — Label + Widget + Value + OverrideDot
        </ParamSection>
        <ExpressionEditor />     — (条件显示: supports_expression)
      </ControlPanel>
      <ApplyResetBar />          — Apply Changes · Reset
    </>
  ) : (
    <EmptyPanelState />          — "Select a node to edit"
  )}
</ParameterPanel>
```

### 10.2 ContextBar 设计

```
┌──────────────────────────────────────────────┐
│  All  │  Template  │  High ISO  │  DSC_0034  │
└──────────────────────────────────────────────┘
```

- 5 个按钮: All / Template / Group名称 / Image名称 / Manual
- 当前层级: 底边 2px solid brand 高亮
- 点击切换 → `useOverrideStore.setScope()` → 参数行根据 scope 显示覆盖状态

### 10.3 PluginHeader 设计

```
[40×40 图标] 名称 v1.0.0
             插件 ID (mono, 10px)
             [类别标签] [能力标签]       ← 彩色 Badges
             描述文字
```

### 10.4 ParamSection 设计

**展开态 (Card)**:
```
┌─ ▼ 分区标题 ──── [覆盖徽章] ─┐
│  ParamRow ×N                  │
│  Inherited from Template      │  ← 来源说明 (条件显示)
└───────────────────────────────┘
```

**折叠态 (CollapsibleCard)**:
```
┌─ ▶ 分区标题 ──── [advanced] ─┐
└───────────────────────────────┘
```

### 10.5 ParamRow 设计

布局: `flex; gap: 8px; align-items: center`

```
[Label 100px]  [Widget flex:1]  [Value 48px]  [Unit]  [OverrideDot 8×8]
  右对齐                         mono,right
```

**三种编辑模式** (由 OverrideDot 控制):

| 模式 | 控件状态 | 来源样式 |
|------|---------|---------|
| ⬜ Inherited | disabled | 灰色小字 "Inherited from Template" |
| 🟡 Override | enabled + 黄色边框 | 黄色文字 "Override at Image layer" |
| 🔵 Expression | disabled (显示结果) | 蓝色边框 "Expression" |

---

## 11. 四级覆盖系统 (Override System)

### 11.1 层级架构

```
Level 1: 📄 Template    — 全局预设，保存为 .json 文件
Level 2: 📂 Group       — 按分组统一覆盖 (ISO/GPS/Time)
Level 3: 🖼 Image       — 单张图片级别覆盖
Level 4: ✏️ Manual      — 临时手动调整 (不自动保存)
```

解析规则: `Manual > Image > Group > Template`

### 11.2 OverrideDot 组件

| 外观 | 状态 | 含义 |
|------|------|------|
| ⬜ 空心圆 (border: 2px solid #556677) | Inherited | 值继承自上级层级 |
| 🟡 实心圆 (background: #d4a74d) | Override | 值写入当前层级 |
| 🔵 实心圆 (background: #4a6fa5) | Expression | 表达式引擎求值 |

### 11.3 存储结构

每个参数在 `useOverrideStore` 中以 `Map<层级, Map<参数ID, 值>>` 存储。
`ParameterResolver` 运行时按优先级合并。

---

## 12. Schema → Widget 动态映射

### 12.1 映射规则

前端 `useSchemaWidget` hook 接收 `OpDescriptor.schema_json`，按以下规则自动推断控件:

| JSON Schema | 映射控件 | 示例 |
|------------|---------|------|
| `type: "number"` + `minimum` + `maximum` | `SliderWidget` (Slider + NumberInput) | ev, temperature, contrast |
| `type: "integer"` + `minimum` + `maximum` | `NumberWidget` (Slider + SpinButton) | x, y, width, height |
| `type: "string"` + `enum` | `EnumWidget` (Dropdown) | format, from, intent |
| `type: "boolean"` | `BoolWidget` (Switch) | flip_h, flip_v |
| `type: "string"` (plain) | `TextWidget` (TextInput + 📂) | source, destination |
| `type: "array"` | `CurveWidget` (曲线编辑器) | curve_r, curve_g, curve_b |

### 12.2 WidgetKind 扩展

`crates/imgcore-schema/src/widgets.rs` 预定义了 14 种特殊控件枚举:

`Slider | Number | Enum | Bool | Color | Point | Size | Path | Curve | MaskHls | Lensfun | Rectangle | Brush`

目前内置算子尚未使用这些 WidgetKind。未来可在 JSON Schema 中添加 `"x-widget": "curve"` 扩展字段来触发对应的特殊渲染器。

### 12.3 数据流

```
invoke('list_operators') → OpDescriptor[]
  → 用户拖入 DAG → 创建节点
  → 选中节点 → usePluginStore.getSchema(node.opId)
  → useSchemaWidget(schema_json)
    → for each property in schema_json.properties:
      → 检测 type/min/max/enum → 匹配 widget
      → 读取 default → 设置初始值
    → for each section: 生成 <ParamSection> + <ParamRow>
  → 渲染
```

---

## 13. SettingsDialog 详细设计

### 13.1 规格

- 尺寸: 520×440px, 不可调整大小
- 打开: TitleBar ⚙️ 按钮 / 快捷键 `Ctrl+,`
- 位置: 居中弹出
- 持久化: `$APPDATA/imgcore/appsettings.json` (JSON)

### 13.2 布局

```
┌─ ⚙ Settings ──────────────────────────────── ✕ ─┐
│  General │ Backend │ Output │ Advanced          │
├──────────────────────────────────────────────────┤
│  (tab content, scrollable, ~300px)              │
├──────────────────────────────────────────────────┤
│                  [Cancel] [Reset] [Save]         │
└──────────────────────────────────────────────────┘
```

### 13.3 标签页内容

**General tab:**
| 设置 | 控件 | 默认 |
|------|------|------|
| Theme | Dropdown (Dark/Light/System) | Dark |
| Language | Dropdown (English/中文/日本語) | English |
| Max Recent Files | SpinButton (5-50) | 10 |
| Check Updates | Switch | On |
| Telemetry | Switch | Off |

**Backend tab:**
| 设置 | 控件 | 默认 |
|------|------|------|
| Server Path | Input + 📂 Browse | `photopipeline-server` |
| Port | SpinButton (1024-65535) | 50051 |
| Auto-start | Switch | On |
| GPU Backend | Dropdown (Auto/CUDA/CPU/CoreML/OpenVINO) | Auto |
| Log Level | Dropdown (Info/Debug/Warn/Error) | Info |

**Output tab:**
| 设置 | 控件 | 默认 |
|------|------|------|
| Default Format | Dropdown | HEIF |
| Default Directory | Input + 📂 Browse | — |
| JPEG Quality | Slider (0-100) | 95 |
| Embed Metadata | Switch | On |
| Thumbnail Size | SpinButton (64-512) | 120 |

**Advanced tab:**
| 设置 | 控件 | 默认 |
|------|------|------|
| Tile Size | SpinButton (256-4096) | 1024 |
| Cache Directory | Input + 📂 Browse | cache/ |
| Max Cache Size | SpinButton (128-8192 MB) | 1024 |
| ExifTool Path | Input + 📂 Browse | exiftool |
| Reset All | Warning Button | (确认对话框) |

---

## 14. BatchMode 详细设计

### 14.1 布局

与 EditMode 通过 ModeSwitch 切换，独立的两栏布局。

### 14.2 批量队列状态

| 状态 | 外观 | 样式 |
|------|------|------|
| **Queued** | ⏳ 灰色圆点 | 默认背景 |
| **Processing** | ● 蓝色 + pulse 动画 | 蓝色边框 + rgba(74,111,165,0.06) 背景 + 进度条 |
| **Complete** | ✅ 绿色 | rgba(90,138,106,0.06) 背景 |
| **Failed** | ❌ 红色 | 红色边框 + rgba(212,106,106,0.06) 背景 |

### 14.3 BatchQueueRow 布局

```
[🖼 36×26] [文件名 | 分辨率·格式·ISO] [进度条 ████░░ 72% | 状态文字]
```

### 14.4 指标计算

| 指标 | 公式 |
|------|------|
| 完成率 | `(done + failed) / total × 100` |
| 速度 | `(done + failed) / (elapsed / 60)` img/min |
| ETA | `(elapsed / pct) × (100 - pct)` |
| 耗时 | start → now |

### 14.5 输出参数

输出参数（格式/压缩/色彩空间）不在 BatchMode 中设置。
用户在 EditMode 中选中 DAG 的 Output 节点，在参数面板中配置输出参数。
BatchMode 仅选择应用哪个 Pipeline 预设。

---

## 15. Zustand 状态管理

### 15.1 Store 定义

| Store | 核心状态 | 用途 |
|-------|---------|------|
| `useAppStore` | `mode: 'edit'\|'batch'`, `loading: boolean`, `backendStatus: 'connected'\|'disconnected'` | 全局应用状态 |
| `useFilmstripStore` | `files: ImageFile[]`, `selectedIndices: Set<number>`, `groups: Group[]`, `sortBy`, `filterText` | 文件管理/缩略图 |
| `usePluginStore` | `operators: OpDescriptor[]`, `nodeSchemas: Map<string, NodeSchemaResponse>` | 算子列表/Schema 缓存 |
| `usePipelineStore` | `nodes: Node[]`, `edges: Edge[]`, `executionState`, `validationStatus` | DAG 管线 |
| `useOverrideStore` | `scopes: Scope[]`, `activeScope: Scope`, `overrides: Map<ScopeID, Map<ParamID, Value>>` | 四级覆盖 |
| `useBatchStore` | `queue: BatchItem[]`, `overallProgress`, `isRunning` | 批量处理 |
| `useSettingsStore` | `settings: AppSettings`, `dirty: boolean` | 应用设置持久化 |

### 15.2 跨 Store 交互

```
Filmstrip.selectImage → Preview.loadImage (useAppStore)
PipelineEditor.nodeSelected → ParameterPanel.showParams (useOverrideStore.setScope)
PluginBrowser.dragToDAG → PipelineStore.addNode (usePluginStore.getSchema)
BatchMode.start → PipelineStore.executeBatch
```

---

## 16. Tauri 通信层

### 16.1 Tauri Commands (22 个)

定义在 `crates/imgcore-tui/src/commands.rs`，前端通过 `invoke('cmd_name', args)` 调用。

| 命令 | 参数 | 返回 | 用途 |
|------|------|------|------|
| `list_images` | — | `Vec<ImageInfo>` | 加载图片列表 |
| `import_images` | `paths: Vec<String>` | — | 导入图片 |
| `remove_image` | `path: String` | — | 移除图片 |
| `read_thumbnail` | `path: String` | `base64` | 读取缩略图 |
| `decode_preview` | `path, pipelineId, zoom` | `PreviewData` | 解码预览 |
| `list_operators` | — | `Vec<OpDescriptor>` | 列出算子 |
| `get_operator_schema` | `opId: String` | `Value` | 获取 Schema |
| `create_pipeline` | `nodeIds` | `PipelineId` | 创建管线 |
| `save_pipeline` | `config: PipelineConfig` | — | 保存管线 |
| `load_pipeline` | `path: String` | `PipelineConfig` | 加载管线 |
| `validate_pipeline` | `pipelineId` | `ValidationResult` | 验证管线 |
| `execute_pipeline` | `pipelineId, imagePath` | — | 执行管线 |
| `start_batch` | `items: Vec<BatchItem>` | `BatchId` | 启动批处理 |
| `cancel_batch` | `batchId` | — | 取消批处理 |
| `pause_batch` | `batchId` | — | 暂停批处理 |
| `retry_failed` | `batchId` | — | 重试失败 |
| `get_batch_status` | `batchId` | `BatchStatus` | 查询状态 |
| `create_group` | `name, condition` | — | 创建分组 |
| `list_groups` | — | `Vec<GroupInfo>` | 列分组 |
| `apply_preset` | `presetId, imageIds` | — | 应用预设 |
| `save_settings` | `settings: Value` | — | 保存设置 |
| `load_settings` | — | `Value` | 加载设置 |

### 16.2 Tauri Events (6 个)

前端通过 `listen('event_name', callback)` 订阅:

| 事件 | 负载 | 触发时机 |
|------|------|---------|
| `pipeline-progress` | `{pipelineId, percent, stage}` | 管线执行进度 |
| `pipeline-stage` | `{pipelineId, nodeId, status}` | 节点执行状态变化 |
| `pipeline-error` | `{pipelineId, error}` | 管线执行错误 |
| `pipeline-done` | `{pipelineId}` | 管线执行完成 |
| `batch-progress` | `{batchId, queue: BatchStatus[]}` | 批量处理进度 |
| `backend-status` | `{connected: bool}` | 后端连接状态 |

---

## 17. 键盘快捷键

| 快捷键 | 作用域 | 行为 |
|--------|--------|------|
| `Ctrl+O` | 全局 | 打开文件 (Filmstrip Import) |
| `Ctrl+E` | 全局 | 执行当前管线 |
| `Ctrl+S` | 全局 | 保存管线 |
| `Ctrl+,` | 全局 | 打开设置 |
| `Ctrl+Tab` | 全局 | 切换 EditMode / BatchMode |
| `Ctrl+=` | Preview | 放大 |
| `Ctrl+-` | Preview | 缩小 |
| `Ctrl+0` | Preview | 重置缩放 (100%) |
| `Ctrl+F` | Preview | 适应窗口 (Fit) |
| `B` | Preview | 切换 Before/After |
| `Ctrl+A` | Filmstrip | 全选 |
| `Escape` | Filmstrip | 清除选择 |
| `Delete` | Filmstrip | 移除选中图片 |
| `Ctrl+Click` | Filmstrip | 追加选择 |
| `Shift+Click` | Filmstrip | 范围选择 |
| `Ctrl+Z` | Pipeline Editor | 撤销 |
| `Ctrl+Shift+Z` | Pipeline Editor | 重做 |
| `Delete/Backspace` | Pipeline Editor | 删除选中节点/边 |
| `Ctrl+C/V` | Pipeline Editor | 复制/粘贴节点 |

---

## 18. 数据流

### 18.1 应用启动流

```
Tauri 启动 → invoke('load_settings')
  → 初始化 Zustand stores
  → invoke('list_images') → useFilmstripStore
  → invoke('list_operators') → usePluginStore
  → 渲染 App → 显示空态
```

### 18.2 图片导入流

```
用户点击 Import → Tauri 文件对话框
  → invoke('import_images', paths) → 后端加载
  → 返回 ImageInfo[] → useFilmstripStore.addFiles()
  → 后台 invoke('read_thumbnail', path) → base64
  → useFilmstripStore.updateThumbnail()
```

### 18.3 DAG 编辑流

```
从 Plugin Browser 拖入 → PipelineStore.addNode(opId)
  → React Flow 渲染新节点
  → 用户连线 → PipelineStore.addEdge(source, target)
  → invoke('validate_pipeline', pipelineId) → ✅/❌
```

### 18.4 参数编辑流

```
选中 DAG 节点 → Panel 显示参数
  → 用户调整参数 → useOverrideStore.setOverride(scope, paramId, value)
  → (可选) invoke('execute_pipeline') 实时预览
  → Preview 更新
```

### 18.5 批量处理流

```
用户切换到 BatchMode → Start All
  → invoke('start_batch', items)
  → listen('batch-progress') → useBatchStore.updateQueue()
  → listen('batch-progress') → 汇总进度条更新
  → 完成 / 取消 / 重试失败
```

---

## 19. 未实现（未来设计）

以下功能在参考设计文档中定义，但当前后端尚未实现，SP4 前端预留扩展点但不实现:

- **14 个参考设计插件**: raw_input, transform, colorspace, lut3d, lens_correct, ai_denoise, exif_rw, gps_set, time_shift, heif_encoder, jxl_encoder, avif_encoder, tiff_encoder, png_encoder（当前仅 10 个后端算子）
- **特殊控件 WidgetKind**: Color, Point, Size, Path, MaskHls, Lensfun, Rectangle, Brush（当前未使用，框架预留）
- **辅助视图 (AuxView)**: Histogram, Map, Waveform, Vectorscope
- **表达式编辑器**: `supports_expression=true` 时的 ✎ 编辑器面板

---

## 附录: 10 个后端算子 Schema 一览

| ID | display_name | 参数 |
|----|-------------|------|
| `image.input` | Image Input | `source: string` |
| `image.output` | File Output | `destination: string`, `format: enum(png,jpeg,tiff,webp,jpeg-xl,avif,heif)` |
| `image.exposure` | Exposure | `ev: number[-10..10]` |
| `image.tone_curve` | Tone Curve | `curve_r/g/b: array[2..256] of number[0..1]` |
| `image.levels` | Levels | `black_point: number[0..1]`, `white_point: number[0..1]`, `gamma: number[0.01..10]` |
| `image.white_balance` | White Balance | `temperature: number[2000..10000]`, `tint: number[-100..100]` |
| `image.contrast` | Contrast | `contrast: number[-1..1]`, `saturation: number[0..2]`, `vibrance: number[0..2]` |
| `image.crop_rotate_flip` | Crop / Rotate / Flip | `x,y,width,height: int`, `angle: number[0..360]`, `flip_h/flip_v: bool` |
| `image.metadata` | Metadata | `tag: string`, `value: string` |
| `image.color_space` | Color Space | `from/to: enum(7)`, `intent: enum(perceptual,relative,saturation,absolute)` |

Encoder 扩展 Schema（用于 Output 节点的 Format 参数细化）:
| Schema | 参数 |
|--------|------|
| `jxl_encoder_schema` | `effort: int[1..9]`, `distance: number[0.1..15]`, `quality: int[0..100]`, `alpha_quality: int[0..100]` |
| `standard_encoder_schema` | `quality: int[1..100]`, `compression: enum(none,lzw,deflate)`, `progressive: bool` |
