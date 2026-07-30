# 界面导览

本章详细讲解 imgcore 的用户界面布局、三种视图模式以及各个面板的交互方式。无论你是从 Lightroom / Darktable 迁移过来的用户，还是第一次接触专业图像处理软件，读完本章你将能够熟练地操作整个界面。

---

## 整体布局

imgcore 采用经典的三栏布局，遵循专业摄影软件的设计惯例：左侧导航、中央预览、右侧编辑。整个界面由 `TitleBar`、主工作区和 `StatusBar` 三部分组成。

```mermaid
flowchart TD
    subgraph TitleBar["TitleBar (44px)"]
        direction LR
        A[App Icon] --> B[App Title: imgcore]
        B --> C[ModeSwitch]
        C --> D[Spacer]
        D --> E[PluginIndicator]
        E --> F[Settings Button]
        F --> G[Window Controls]
    end

    subgraph MainArea["主工作区 - 三栏布局"]
        direction LR
        subgraph Left["左侧面板"]
            L1[Filmstrip<br/>缩略图列表<br/>240px 可调]
        end
        subgraph Center["中央区域"]
            C1[PipelineEditor<br/>DAG 管线编辑<br/>或 PreviewCanvas 预览]
        end
        subgraph Right["右侧面板"]
            R1[ParameterPanel<br/>参数编辑<br/>280px 可调]
        end
    end

    subgraph StatusBar["StatusBar (36px)"]
        direction LR
        S1[Left: 文件数/处理状态] --> S2[Center: 内存使用]
        S2 --> S3[Right: 缩放/色彩空间/位深]
    end

    TitleBar --> MainArea
    MainArea --> StatusBar
```

### 布局关键数字

| 区域 | 高度/宽度 | 是否可调整 | 最小尺寸 | 最大尺寸 |
|------|----------|-----------|---------|---------|
| TitleBar | 44px | 否 | — | — |
| StatusBar | 36px | 否 | — | — |
| Filmstrip (左栏) | 随窗口 | 是 | 180px | 400px |
| ParameterPanel (右栏) | 随窗口 | 是 | 240px | 400px |
| 中央区域 | 随窗口 | 是（自适应） | 320x240 | 不限 |

面板之间的分割线支持拖拽调整宽度，将鼠标悬停在分割线上，当光标变为双向箭头时，按住拖拽即可。

### 设计系统总览

imgcore 使用深色主题（符合专业摄影软件的惯例），所有颜色、间距、阴影、字体均由统一的设计令牌系统管理：

**背景色层级**（从底到顶）：

| 层级 | 色值 | 用途 |
|------|------|------|
| 最底层 `--clr-bg-base` | `#1a1a1a` | App 根容器、TitleBar、StatusBar |
| 表面层 `--clr-bg-surface` | `#222222` | 面板、卡片表面 |
| 升高层 `--clr-bg-elevated` | `#2a2a2a` | 弹窗、菜单、对话框 |
| 悬停层 `--clr-bg-hover` | `#333333` | 按钮悬停、列表项悬停 |
| 激活层 `--clr-bg-active` | `#3a3a3a` | 选中态、激活标签页 |

---

## TitleBar — 顶部标题栏

TitleBar 是 imgcore 的顶层导航组件，高度固定为 44px。除了显示应用名称外，它承载了视图模式切换和全局操作入口。

### 组件构成

```
┌─────────────────────────────────────────────────────────────────┐
│  [imgcore图标] imgcore    [Library] [Develop] [Batch]    [⚙️] [—][□][×] │
└─────────────────────────────────────────────────────────────────┘
```

从左到右依次为：

1. **应用图标 + 名称** — 显示在左侧，同时整个 TitleBar 是 Tauri 窗口的拖拽区域
2. **ModeSwitch（模式切换）** — 三个标签页：Library（图库）、Develop（编辑）、Batch（批处理）
3. **插件状态指示器** — 显示插件加载状态的小圆点
4. **设置按钮** — 齿轮图标，打开设置对话框
5. **窗口控制按钮** — 最小化、最大化/还原、关闭（Tauri 原生）

### ModeSwitch 详解

ModeSwitch 是视图切换的核心入口，采用分段按钮组设计：

| 视图 | 快捷键 | 用途 |
|------|--------|------|
| Library | `Ctrl+1` | 浏览和管理照片库 |
| Develop | `Ctrl+2` | 单张照片编辑（DAG 管线编辑） |
| Batch | `Ctrl+3` | 批量处理多张照片 |

**交互行为**：
- 点击标签页立即切换视图，伴随平滑过渡动画（150ms ease-out）
- 当前激活的标签页以蓝色主题色高亮
- 切换视图时，相关 Zustand Store 自动清空临时状态

### 拖拽行为

整个 TitleBar 被标记为 Tauri 的 `data-tauri-drag-region`，因此：

- 在 TitleBar 任意位置拖拽移动窗口
- 双击 TitleBar 切换窗口最大化/还原
- 应用图标区域也参与拖拽，不会触发额外行为

---

## StatusBar — 底部状态栏

StatusBar 高度固定为 36px，显示当前工作状态的概要信息。从左到右分为三个区段。

### 组件构成

```
┌─────────────────────────────────────────────────────────────────┐
│  24 images selected | Idle         RAM: 1.2GB/8GB         66% sRGB 32-bit │
└─────────────────────────────────────────────────────────────────┘
```

**左段 — 文件状态**：
- 文件计数：显示库中文件总数和当前选中数，如 "24 images selected"
- 处理状态：显示当前是否在处理中，如 "Processing..." 或 "Idle"

**中段 — 资源监控**：
- 内存使用：显示当前应用的内存占用，如 "RAM: 1.2GB / 8GB"
- 当内存使用超过 80% 时，数值变黄色；超过 95% 变红色

**右段 — 图像信息**：
- 缩放比例：显示当前预览的缩放倍率，如 "66%"
- 色彩空间标签：如 "sRGB"、"Display P3"、"ProPhoto"
- 位深：如 "32-bit float"（imgcore 内部始终使用 32 位浮点处理）
- 批处理进度（缩略版）：当批处理运行时，显示迷你进度条

---

## 三栏主工作区

### 左侧：Filmstrip（缩略图面板）

Filmstrip 是照片浏览器，默认宽度 240px，可通过右侧分割线调整大小。

**层级结构**：

```
<Filmstrip>
├── <SidebarHeader>              # "Library" 标题 + 折叠按钮
├── <FilmstripToolbar>           # 工具栏: 导入/新建组
├── <FilterBar>                  # 搜索/筛选栏
├── <GroupTree>                  # 分组树
├── <SortBar>                    # 排序栏
├── <MultiSelectBar>             # 多选操作栏（选中多张时显示）
├── <ImageList>                  # 虚拟滚动缩略图列表
│   └── <ImageCard>              # 单张缩略图卡片 (60x60px)
└── <EmptyState>                 # 无文件时提示
```

**ImageCard（缩略图卡片）** 视觉规格：
- 大小：60x60px 固定尺寸
- 默认状态：显示缩略图，底部文件名（截断显示）
- 选中状态：2px 蓝色 `--clr-accent` 边框，左上角显示选中序号
- 悬停状态：背景变亮，右上角出现评星按钮
- 覆盖状态：左下角显示 OverrideDot 覆盖指示点
- 加载状态：灰色占位 + 脉冲动画
- 错误状态：显示破损图标覆盖层

**交互方式**：
- 单击选中一张照片
- `Ctrl+单击` 多选（切换）
- `Shift+单击` 范围选择
- 拖拽文件到 Filmstrip 导入新照片

> Filmstrip 的详细操作见《文件管理》一章。

### 中央区域

中央区域是 imgcore 的核心工作区，根据当前视图模式显示不同的内容：

**Develop 模式** 下分为两个子区域：

```
┌──────────────────────────────────────────────────┐
│  PipelineEditor (上半部分)                        │
│  ┌────────────────────────────────────────────┐  │
│  │   DAG 管线画布                               │  │
│  │   [节点A] → [节点B] → [节点C]                │  │
│  │                                              │  │
│  └────────────────────────────────────────────┘  │
│  ──── 可拖拽分割线 ────                          │
│  ┌────────────────────────────────────────────┐  │
│  │   PreviewCanvas (下半部分)                   │  │
│  │   图像预览区域                                │  │
│  └────────────────────────────────────────────┘  │
└──────────────────────────────────────────────────┘
```

上下分割区域可以通过中间的拖拽手柄调整比例。

- **PipelineEditor**：使用 ReactFlow 驱动的 DAG 节点编辑器，支持拖拽添加节点、连线、框选、缩放等操作
- **PreviewCanvas**：显示当前选中照片的编辑效果，支持缩放、平移、Before/After 对比

> 这两个组件的详细使用方式分别在《管线编辑》和《预览与对比》中讲解。

**Library 模式** 下，中央区域切换为图库视图，以大尺寸缩略图网格显示全部照片。

**Batch 模式** 下，中央区域切换为批量处理视图，包含队列列表、进度概览和日志面板。

### 右侧：ParameterPanel（参数面板）

ParameterPanel 是参数编辑区，默认宽度 280px，可通过左侧分割线调整大小。当在 PipelineEditor 中选中一个节点时，该面板显示对应的参数控件。

**层级结构**：

```
<ParameterPanel>
├── <ContextBar>                 # 覆盖层级上下文栏 (4层按钮)
├── <PluginHeader>               # 选中插件信息
│   ├── <PluginIcon>             # 类别图标
│   ├── <PluginName>             # 名称
│   ├── <PluginDescription>      # 描述
│   └── <EnableToggle>           # 启用/禁用开关
├── <ControlPanel>               # 可滚动参数区域
│   ├── <ParamSection>           # 参数分组
│   │   ├── <SectionHeader>      # 分组标题
│   │   └── <ParamRow>           # 单行参数 (标签 + 控件)
│   └── ...
└── <AuxView>                    # 辅助视图 (曲线/HSL/直方图)
```

**ContextBar（覆盖层级上下文栏）**：
位于参数面板顶部，显示 4 个层级按钮，用于切换当前编辑的覆盖层级。关于覆盖系统的详细说明见《四级覆盖系统》一章。

**未选中节点时的状态**：
当没有选中任何节点时，参数面板显示占位文字 "Select a node to edit"，引导用户进行操作。

**控件体系**：
参数控件由后端 JSON Schema 自动推断生成，共 14 种 Widget 类型：

| Widget 类型 | 适用参数 | 交互方式 |
|------------|---------|---------|
| Slider | 有界数值（如曝光度 EV） | 拖拽滑块、Shift+精细调节、双击复位 |
| Number | 精确数值（如裁剪坐标） | 输入、上下箭头、滚轮 |
| Enum | 枚举选项（如输出格式） | 下拉菜单选择 |
| Bool | 开关选项（如水平翻转） | 切换开关 |
| Color | 颜色选择 | 色块点击弹出拾色器 |
| Point/Size | 坐标/尺寸 | 双数值输入框并排 |
| Path | 文件路径 | 路径输入 + 文件选择器按钮 |
| Curve | 色调曲线 | 拖拽控制点、添加/删除点 |
| Lensfun | 镜头校正 | 镜头数据库选择 + 参数滑块 |
| Rectangle | 裁剪区域 | 坐标+尺寸输入 + 画布叠加层 |
| Brush | 笔刷 | 笔刷大小/硬度/流量滑块 |
| MaskHls | HSL 蒙版 | 色相环 + 范围滑块 |

每个控件都支持：
- 实时值更新（拖动中 50ms 防抖，停止后 300ms 防抖）
- 右键菜单：复位默认值、复制/粘贴值
- 覆盖状态指示（见四级覆盖系统）

---

## 视图模式详解

### Develop 模式（编辑模式）

Develop 是 imgcore 的核心视图，面向单张照片的精细化编辑。整个界面围绕 DAG 管线编辑器构建。

**适合场景**：
- 单张照片的调色、裁剪、校正
- 构建和测试新的编辑管线
- 对比编辑前后的效果

**打开方式**：点击 TitleBar 的 "Develop" 标签，或按 `Ctrl+2`

```mermaid
flowchart LR
    subgraph DevelopView["Develop 视图工作流"]
        A[Filmstrip<br/>选择照片] --> B[PipelineEditor<br/>构建/编辑管线]
        B --> C[PreviewCanvas<br/>实时预览效果]
        C --> D[ParameterPanel<br/>调整参数]
        D --> B
        D --> E[覆盖系统<br/>管理覆盖层级]
        E --> D
    end
```

### Library 模式（图库模式）

Library 模式提供照片库的整体浏览和管理功能。

**适合场景**：
- 浏览全部照片
- 搜索和筛选照片
- 管理文件分组
- 照片评星和标记

**布局特点**：
- Filmstrip 面板扩展，显示更详细的文件信息
- 中央区域显示大尺寸缩略图网格
- ParameterPanel 隐藏或缩小
- 提供批量操作功能（批量评星、批量分组）

### Batch 模式（批处理模式）

Batch 模式用于将同一编辑管线应用到多张照片上。

**适合场景**：
- 大批量照片的统一调色
- 格式转换和批量导出
- 自动化工作流

**布局特点**：
- 左侧：BatchQueue（队列列表）
- 中央上方：BatchProgress（进度概览）
- 中央下方：BatchLog（日志面板）
- 右侧：BatchControls（控制按钮 + 输出配置）

> 详见《批处理》一章。

---

## 面板交互操作

### 面板折叠与展开

每个面板都支持折叠操作：

- 点击面板标题栏的折叠按钮（▲/▼）
- 折叠后面板变为窄条，仅显示标题
- 快捷键 `Ctrl+B` 切换所有面板展开/折叠

### 面板宽度调整

- 将鼠标悬停在面板之间的分割线上
- 当光标变为 `↔` 时，按住鼠标左键拖拽
- 拖拽到满意宽度后释放鼠标
- 宽度限制在面板的最小和最大尺寸之间

### 右键菜单

在以下区域右键单击可以打开上下文菜单：

| 区域 | 菜单选项 |
|------|---------|
| 缩略图卡片 | 打开、评星、添加到分组、删除 |
| DAG 节点 | 删除、复制、启用/禁用、复位 |
| DAG 画布空白 | 粘贴、自动布局、适配视图 |
| 参数行 | 复位默认值、复制值、粘贴值 |
| 分组树节点 | 重命名、删除分组 |

---

## PluginBrowser — 插件浏览器

PluginBrowser 位于左侧面板中（通常在 Filmstrip 下方），列出所有可用的图像处理算子。

**组件层级**：

```
<PluginBrowser>
├── <SidebarHeader>           # "Plugins" 标题
├── <PluginSearch>            # 搜索框 "Search plugins..."
└── <PluginList>              # 可滚动列表
    └── <PluginCard>          # 单个插件卡片 (可拖放)
```

**PluginCard 视觉规格**：
- 高度 36px
- 左侧：类别图标（按 OpCategory 区分）
- 中间：显示名称
- 右侧：拖拽把手图标（6 点阵）
- 悬停时背景变亮

**内置算子列表**（共 10 个）：

| 算子 ID | 显示名称 | 类别 | 用途 |
|---------|---------|------|------|
| `image.input` | Image Input | Input | 输入照片源 |
| `image.output` | File Output | Output | 输出处理结果 |
| `image.exposure` | Exposure | Filter | 曝光补偿 |
| `image.tone_curve` | Tone Curve | Transform | 色调曲线 |
| `image.levels` | Levels | Transform | 色阶调整 |
| `image.white_balance` | White Balance | Color | 白平衡 |
| `image.contrast` | Contrast/Sat/Vibrance | Filter | 对比度/饱和度/自然饱和度 |
| `image.crop_rotate_flip` | Crop/Rotate/Flip | Geometry | 裁剪/旋转/翻转 |
| `image.metadata` | Metadata | Metadata | 元数据编辑 |
| `image.color_space` | Color Space | Color | 色彩空间转换 |

**使用方式**：
1. 在 PluginBrowser 中搜索或浏览算子
2. 拖拽算子卡片到 PipelineEditor 画布中
3. 释放鼠标，节点即被创建

---

## 窗口操作

### 全屏模式

- 按 `F11` 或点击预览工具栏的全屏按钮进入全屏
- 按 `Esc` 退出全屏

### 窗口缩放

- 拖动窗口边缘或角落调整大小
- 所有面板会自动适应窗口尺寸变化
- 预览区域会根据窗口大小自动调整显示比例

### 多显示器支持

- 支持在多显示器环境下正常显示
- 窗口在不同 DPI 的显示器之间移动时自动缩放
- 支持显示器热插拔（未来版本增强）

---

## 常见问题

**Q: 面板拖不动怎么办？**  
A: 确保鼠标对准了分割线的精确位置（约 2px 宽的区域），光标变为双向箭头后再拖拽。

**Q: 视图模式切换后参数会丢失吗？**  
A: 不会。当前 DAG 管线和参数会持久化保存。切换视图再切回后，管线状态保持不变。

**Q: 如何重置面板布局？**  
A: 目前不支持一键重置布局，但所有面板宽度可以通过拖拽重新调整。

**Q: 可以自定义面板顺序吗？**  
A: 当前版本不支持面板位置的拖拽重新排列。布局顺序固定为左侧 Filmstrip、中央预览/编辑、右侧参数面板。

**Q: 界面文字太小怎么办？**  
A: imgcore 使用 12px 作为基础字号（摄影软件惯例）。你可以在设置中调整界面缩放比例（未来版本支持）。

---

## 本章小结

通过本章的学习，你应该已经掌握了 imgcore 的整体界面布局和各个面板的基本操作。核心要点：

1. **三栏布局**：左侧缩略图、中央编辑/预览、右侧参数编辑
2. **三种视图**：Library（浏览）、Develop（编辑）、Batch（批处理）
3. **TitleBar** 负责模式切换和全局操作
4. **StatusBar** 显示文件和系统状态
5. **ParameterPanel** 根据 JSON Schema 自动生成多种参数控件
6. **PluginBrowser** 提供 10 个内置算子，通过拖拽添加到 DAG

接下来，请进入[管线编辑](./pipeline-editing)章节，学习如何使用 DAG 节点编辑器构建你的第一条处理管线。
