# PluginBrowser 视觉设计

> **版本**: 1.0
> **状态**: ✅ 已确认
> **最后更新**: 2026-07-26
> **所属项目**: PhotoPipeline 界面全面重设计
> **设计语言**: Fluent 2 深色主题

---

## 1. 组件概述

PluginBrowser 位于左侧栏（Sidebar）的下半部分，Filmstrip 文件列表下方。它列出所有可用的图像处理算子（插件），支持搜索过滤和拖拽到 DAG 画布进行管线编辑。

```
┌──────────────────────────────────┐
│ PLUGINS · 14                     │ ← PluginHeader
├──────────────────────────────────┤
│ 🔍 Search plugins...             │ ← PluginSearch
├──────────────────────────────────┤
│ 📷 raw_input      Input    ⠿    │ ← PluginCard（可拖拽）
│ 🔄 transform      Transform ⠿   │
│ 🎨 colorspace     Color    ⠿    │
│ 🧊 lut3d          Color    ⠿    │
│ ✨ ai_denoise     Enhance  ⠿    │
│ 🔍 lens_correct   Correct  ⠿    │
│ 🏷️ exif_rw       Metadata ⠿    │
│ 📍 gps_set        Metadata ⠿    │
│ ⏰ time_shift     Metadata ⠿    │
│ 🖼️ heif_encoder   Export   ⠿    │
│ 🖼️ jxl_encoder    Export   ⠿    │
│ 🖼️ avif_encoder   Export   ⠿    │
│ 🖼️ tiff_encoder   Export   ⠿    │
│ 🖼️ png_encoder    Export   ⠿    │
└──────────────────────────────────┘
```

---

## 2. 侧栏完整结构

```
┌─── Sidebar (272px, 180–400px) ──────────────────────┐
│                                                      │
│  ┌─── Filmstrip ─────────────────────────────────┐  │
│  │  Header | Toolbar | Filter | MultiSelect      │  │
│  │  ImageList + GroupChips                       │  │
│  └═══════════════════════════════════════════════┘  │  ← 水平分隔线
│  ┌─── PluginBrowser ─────────────────────────────┐  │
│  │  PluginHeader | PluginSearch | PluginList     │  │
│  └───────────────────────────────────────────────┘  │
│                                                      │
└──────────────────────────────────────────────────────┘
```

**布局规则**：
- Filmstrip（上）和 PluginBrowser（下）由 `1px solid --neutralStroke1` 水平分隔线分割
- Filmstrip 上方的文件列表自适应高度
- PluginBrowser 占据剩余垂直空间（`flex: 1; min-height: 0`）
- 两侧区域各自独立滚动

---

## 3. 视觉规格

### 3.1 PluginHeader

| 属性 | 值 |
|------|-----|
| 高度 | 32px |
| 内边距 | 0 16px |
| 标题 | "PLUGINS" — 10px uppercase, --neutralFg3, font-weight 600 |
| 计数 | "14" — 9px, --neutralFg4, 右对齐 |
| 顶部分隔线 | 1px solid --neutralStroke1（与 Filmstrip 分割） |
| 底部分隔线 | 1px solid --neutralStroke1 |
| 背景 | --neutralBg2 |

### 3.2 PluginSearch

| 属性 | 值 |
|------|-----|
| 内边距 | 6px 12px |
| 搜索框高度 | 26px |
| 搜索框背景 | --neutralBg2 |
| 搜索框边框 | 1px solid --neutralStroke1 |
| 搜索框圆角 | 4px (--radiusMedium) |
| 字体 | 10px (--fontSizeCaption1) |
| 占位文字 | "Search plugins..." — --neutralFg4 |

### 3.3 PluginList

| 属性 | 值 |
|------|-----|
| 滚动 | overflow-y: auto |
| 内边距 | 4px 8px |
| 滚动条 | 4px 宽，--neutralStroke2 色 |
| 填充 | flex: 1（占据所有剩余空间） |

### 3.4 PluginCard

| 属性 | 值 |
|------|-----|
| 布局 | flex 行，图标 + 名称 + 类别标签 + 拖拽把手 |
| 高度 | ~32px |
| 内边距 | 5px 8px |
| 圆角 | 4px (--radiusMedium) |
| 底部间距 | 1px |
| 光标 | grab（拖拽时 → grabbing） |

**状态样式**：

| 状态 | 边框 | 背景 |
|------|------|------|
| 默认 | transparent | transparent |
| 悬停 | 1px solid --neutralStroke1 | --neutralBg3 |
| 选中 | 1px solid --brandFg1 | rgba(71,158,245,0.06) |
| 拖拽中 | transparent | 原卡片 opacity: 0.5 |

**内部元素**：

| 元素 | 规格 |
|------|------|
| **图标 (pc-icon)** | 20×20px, 圆角 2px, 类别色 15% 透明度背景 |
| **名称 (pc-name)** | 12px / font-weight 500 / flex:1 |
| **类别标签 (pc-cat)** | 7px / --neutralFg4 / --neutralBg3 背景 / 圆角 2px |
| **拖拽把手 (pc-handle)** | ⠿ 字符 / --neutralFg4 / hover/选中时显示 |

---

## 4. 全部 14 个内置插件

| # | ID | 类别 | 色标 | 图标 |
|---|----|------|------|------|
| 1 | raw_input | Input | `#ef4444` 红 | 📷 |
| 2 | transform | Transform | `#06b6d4` 青 | 🔄 |
| 3 | colorspace | Color | `#8b5cf6` 紫 | 🎨 |
| 4 | lut3d | Color | `#ec4899` 粉 | 🧊 |
| 5 | lens_correct | Correct | `#6366f1` 靛 | 🔍 |
| 6 | ai_denoise | Enhance | `#a855f7` 紫 | ✨ |
| 7 | exif_rw | Metadata | `#3b82f6` 蓝 | 🏷️ |
| 8 | gps_set | Metadata | `#10b981` 绿 | 📍 |
| 9 | time_shift | Metadata | `#f59e0b` 黄 | ⏰ |
| 10 | heif_encoder | Export | `#14b8a6` 青绿 | 🖼️ |
| 11 | jxl_encoder | Export | `#f97316` 橙 | 🖼️ |
| 12 | avif_encoder | Export | `#22c55e` 绿 | 🖼️ |
| 13 | tiff_encoder | Export | `#64748b` 灰蓝 | 🖼️ |
| 14 | png_encoder | Export | `#0ea5e9` 天蓝 | 🖼️ |

**类别统计**：
| 类别 | 数量 | 插件 |
|------|:----:|------|
| Input | 1 | raw_input |
| Transform | 1 | transform |
| Color | 2 | colorspace, lut3d |
| Correct | 1 | lens_correct |
| Enhance | 1 | ai_denoise |
| Metadata | 3 | exif_rw, gps_set, time_shift |
| Export | 5 | heif, jxl, avif, tiff, png |

---

## 5. 组件层级

```
<Sidebar>                         # 左侧栏容器
│
├── <Filmstrip>                   # 文件列表区（详见 Filmstrip 设计文档）
│   ├── SidebarHeader
│   ├── FilmstripToolbar
│   ├── FilterBar
│   ├── MultiSelectBar
│   ├── ImageList
│   │   ├── ImageCard × N
│   │   └── GroupChips
│   └── [水平分隔线]              # 1px solid --neutralStroke1
│
└── <PluginBrowser>               # 插件浏览器（flex: 1）
    ├── PluginHeader              # "PLUGINS · 14"
    ├── PluginSearch              # 搜索框
    └── PluginList                # 可滚动列表（flex: 1, overflow-y: auto）
        ├── PluginCard × N        # 可拖拽卡片
        │   ├── PluginIcon        # 20×20px, 类别色
        │   ├── PluginName        # 插件 ID
        │   ├── PluginCategory    # 类别标签
        │   └── DragHandle        # ⠿ 拖拽把手
        └── [空态]                # 搜索无结果时显示
```

---

## 6. 交互行为

| 操作 | 响应 |
|------|------|
| 点击 PluginCard | 选中高亮（蓝色边框 + 背景） |
| 拖拽 PluginCard 到 DAG 画布 | cursor: grab → grabbing，原卡片半透明 |
| 在搜索框输入文字 | 实时过滤 PluginList（300ms debounce） |
| 搜索无匹配 | 显示 "No plugins found" 空态提示 |

---

## 7. 状态矩阵

| 状态 | 触发条件 | UI 表现 |
|------|---------|--------|
| 默认 | 正常显示 | 14 个 PluginCard 列表，搜索框空 |
| 搜索中 | 输入关键词 | 实时过滤匹配插件 |
| 搜索空 | 无匹配结果 | "No plugins found" 空态文字 |
| 选中 | 点击卡片 | --brandFg1 边框 + 蓝色 6% 背景 |
| 拖拽 | 拖拽卡片到 DAG | 原卡片 opacity: 0.5，拖拽物跟随光标 |
| 拖放成功 | 释放到 DAG 画布 | DAG 创建新节点，卡片恢复正常 |

---

## 8. 数据流

```
PluginStore (Zustand)
├── plugins: PluginEntry[]          # 14 个内置插件
├── categories: string[]            # 7 个类别
├── searchQuery: string             # 搜索关键词
├── selectedPluginId: string | null # 当前选中
└── filteredPlugins: computed       # searchQuery 过滤后的列表
```

---

## 9. 设计确认记录

| 项目 | 决策 | 状态 |
|------|------|------|
| 位置 | 左侧栏下半部分，Filmstrip 下方 | ✅ 已确认 |
| 与 Filmstrip 分割 | 1px solid --neutralStroke1 水平线 | ✅ 已确认 |
| 侧栏宽度 | 272px（可调 180–400px），Filmstrip 共享 | ✅ 已确认 |
| 插件数量 | 14 个内置，7 个类别 | ✅ 已确认 |
| PluginCard 样式 | 紧凑行布局：图标 + 名称 + 类别标签 + 拖拽把手 | ✅ 已确认 |
| 拖拽交互 | @dnd-kit，拖到 DAG 画布创建节点 | ✅ 已确认 |
| 搜索过滤 | 实时过滤，300ms debounce | ✅ 已确认 |
| 视觉风格 | Fluent 2 深色，各插件独立色标 | ✅ 已确认 |
