# Filmstrip 视觉设计

> **版本**: 1.0
> **状态**: ✅ 已确认
> **最后更新**: 2026-07-26
> **所属项目**: PhotoPipeline 界面全面重设计
> **设计语言**: Fluent 2 深色主题

---

## 1. 组件概述

Filmstrip 是 PhotoPipeline 的左侧面板（侧栏），默认宽度 272px，可调范围 180–400px。它提供照片文件的浏览、选择、搜索、分组功能，是 Develop 和 Library 模式的通用文件浏览器。

```
┌──────────────────────┐
│ LIBRARY · 12 images  │ ← SidebarHeader
├──────────────────────┤
│ 📂 Import Clear  Sort│ ← FilmstripToolbar
├──────────────────────┤
│ 🔍 Search...  [All]  │ ← FilterBar
├──────────────────────┤
│ 3 images selected    │ ← MultiSelectBar (selected > 0 时显示)
│ [Group] [Batch]      │
├──────────────────────┤
│ 🌄 DSC_0034.ARW  ◉   │ ← ImageCard (选中态 + OverrideDot)
│ 🏔 PANO_001.DNG  ┅   │ ← ImageCard (多选态)
│ 🌆 IMG_8821.CR3  ┅   │ ← ImageCard (多选态)
│ 🎆 night_012.NEF     │ ← ImageCard (默认态，带标签)
│ 🌿 macro_03.RAF      │ ← ImageCard (默认态)
│                      │
│ Groups: [High ISO 4] │ ← GroupChips (紧凑芯片式)
│         [Night 3]    │
│         [Chengdu 5] [+]│
└──────────────────────┘
```

---

## 2. 布局结构

```
┌─── SidebarHeader ───────────────────────────────────┐ 32px
│ "LIBRARY"                   计数 "12 images"        │
├─── FilmstripToolbar ────────────────────────────────┤ auto
│ [Import] [Clear]                [Sort ▾]            │
├─── FilterBar ───────────────────────────────────────┤ auto
│ [🔍 Search...         ] [All ▾]                    │
├─── MultiSelectBar (条件显示) ───────────────────────┤ auto
│ "3 images selected"  [Group] [Batch]               │
├─── ImageList (flex: 1, 可滚动) ─────────────────────┤ flex: 1
│ ┌──────────────────────────────────────────────────┐│
│ │ ImageCard (选中 / 多选 / 默认 / 标签 / Override) ││
│ │ ...                                              ││
│ └──────────────────────────────────────────────────┘│
├─── GroupChips ──────────────────────────────────────┤ auto
│ [● High ISO 4] [● Night 3] [● Chengdu 5] [+]       │
└─────────────────────────────────────────────────────┘
```

---

## 3. 视觉规格

### 3.1 容器

| 属性 | 值 |
|------|-----|
| 默认宽度 | 272px |
| 可调范围 | 180–400px |
| 背景色 | `--neutralBg1` (#141414) |
| 右侧分隔 | `1px solid --neutralStroke1` (#383838) |
| 折叠态 | 12px 窄条 + ≡ 图标 |

### 3.2 SidebarHeader

| 属性 | 值 |
|------|-----|
| 高度 | 32px |
| 内边距 | 0 16px (0 `--spacingL`) |
| 标题 | "LIBRARY" — 10px uppercase, --neutralFg3, font-weight 600 |
| 计数 | "12 images" — 9px, --neutralFg4, 右对齐 |
| 底部分隔 | 1px solid --neutralStroke1 |

### 3.3 FilmstripToolbar

| 属性 | 值 |
|------|-----|
| 内边距 | 6px 12px |
| 布局 | flex，gap 4px |
| Import 按钮 | `btn--p` 主色（--brandFg1 背景） |
| Clear / Sort | `btn--s` 透明背景 |
| Sort 按钮 | 右侧对齐（margin-left: auto） |

### 3.4 FilterBar

| 属性 | 值 |
|------|-----|
| 内边距 | 6px 12px |
| 搜索框 | 高度 26px，`--neutralBg2` 背景，10px 字体 |
| 类型选择 | 宽度 80px 下拉框 |

### 3.5 MultiSelectBar

| 属性 | 值 |
|------|-----|
| 显示条件 | 选中文件数 > 0 |
| 背景 | `rgba(213,153,0,0.06)` 浅黄 |
| 文字 | "3 images selected" — 12px, --warningFg |
| 按钮 | [Group] [Batch] 悬浮操作 |

### 3.6 ImageCard

| 属性 | 默认 | 选中 (sel) | 多选 (multi) |
|------|------|-----------|-------------|
| 边框 | transparent | 1px solid `--brandFg1` | 1px dashed `--brandFg1` |
| 背景 | transparent | `rgba(71,158,245,0.06)` | transparent |
| 悬停 | `--neutralBg3` | — | — |
| 圆角 | 8px (`--radiusLarge`) | 8px | 8px |

**尺寸结构：**
```
┌──────────────────────────────────────────────────┐
│ ┌──────────┐                                    │
│ │          │  DSC_0034.ARW        24 MB  ◉ ←OD  │
│ │ 52×36px  │  6000×4000  ARW                    │
│ │          │  [High ISO] ← 标签                  │
│ └──────────┘                                    │
└──────────────────────────────────────────────────┘
```

| 子元素 | 属性 |
|--------|------|
| 缩略图 | 52×36px，`--neutralBg3`，圆角 4px |
| 文件名 | 11px / font-weight 500 / 单行截断 |
| 元数据 | 9px / `--neutralFg4` / 分辨率+格式 |
| 文件大小 | 9px / `--neutralFg4` / flex-shrink: 0 |
| 标签 (ic-tag) | 8px / `--warningFg` / 黄色半透明背景 / 条件显示 |
| OverrideDot | 8×8px 黄色圆点 / 右下角 / 条件显示 |

**OverrideDot 三态：**

| 状态 | 样式 | 色值 |
|------|------|------|
| 继承 (inherited) | 空心圆 | `1.5px solid --neutralStroke2` |
| 覆盖 (override) | 实心圆 | `--warningFg` (#d59900) |
| 表达式 | 紫色圆点 | `--expressionFg` (#b084f4) |

### 3.7 GroupChips（紧凑芯片式）

| 属性 | 值 |
|------|-----|
| 位置 | 列表底部，flex-wrap 水平排列 |
| 样式 | 芯片 (chip)，圆角 10px |
| 背景 | `--neutralBg3` (#292929) |
| 间距 | gap 6px，padding 4px 8px |
| 色点 | 5×5px 圆点，颜色区分分组 |
| 计数 | `--neutralFg4` 灰色数字 |
| 新建按钮 | + 行内按钮，`--neutralFg4` |

---

## 4. 组件层级

```
<Filmstrip>                      # 容器，flex 列
├── <SidebarHeader>              # "LIBRARY" 标题 + 计数
├── <FilmstripToolbar>           # Import / Clear / Sort 按钮
├── <FilterBar>                  # 搜索框 + 类型过滤
├── <MultiSelectBar>             # 条件显示多选操作栏
├── <ImageList>                  # 虚拟滚动容器 (flex: 1)
│   ├── <ImageCard>              # 缩略图卡片（重复）
│   │   ├── 缩略图区 (52×36px)
│   │   ├── 信息区（文件名 + 元数据 + 标签）
│   │   ├── 文件大小
│   │   └── OverrideDot（条件显示）
│   └── <GroupChips>             # 紧凑芯片式分组
│       ├── GroupChip × N        # 单个分组芯片
│       └── AddButton (+)        # 新建分组
└── <EmptyState>                 # 空态引导（无文件时替代 ImageList）
```

---

## 5. 状态矩阵

| 状态 | 触发条件 | UI 表现 |
|------|---------|--------|
| **空态** | 无文件 | 📂 图标 + "Import images to get started" + 引导文字 + Import 按钮 |
| **加载中** | 扫描目录 / 读取缩略图 | 灰色脉冲占位块 (skeleton) |
| **单张选中** | 单击 ImageCard | 1px --brandFg1 实线边框 + 蓝色背景 |
| **多张选中** | Ctrl+单击 / Shift+范围 | 1px --brandFg1 虚线边框 + MultiSelectBar 显示 |
| **覆盖标记** | 参数被覆盖 | 右下角黄色 OverrideDot |
| **带标签** | 照片被标记 | 黄色文字角标（如 "High ISO"） |
| **拖入文件** | OS 文件拖入 | 边框高亮 + "Drop to import" 提示 |

---

## 6. 交互行为

| 操作 | 响应 |
|------|------|
| 单击 ImageCard | 单张选中，蓝色边框 |
| Ctrl+单击 | 切换多选状态 |
| Shift+单击 | 范围选择 |
| 搜索输入 | 实时过滤列表（300ms debounce） |
| 分组点击 | 过滤显示该组照片 |
| 拖拽文件到 Filmstrip | 导入文件（OS 文件管理器） |

---

## 7. 设计确认记录

| 项目 | 决策 | 状态 |
|------|------|------|
| 默认宽度 | 272px（可调 180–400px） | ✅ 已确认 |
| 分组样式 | 芯片式 (chip)，紧凑融合在列表底部 | ✅ 已确认 |
| ImageCard 三态 | 默认 / 选中(实线) / 多选(虚线) | ✅ 已确认 |
| 标签 | 黄色角标，条件显示 | ✅ 已确认 |
| OverrideDot | 黄色/紫色/空心三态 | ✅ 已确认 |
| MultiSelectBar | 选中 > 0 时出现 | ✅ 已确认 |
| 空态 | 图标 + 引导文字 + Import 按钮 | ✅ 已确认 |
| 视觉风格 | Fluent 2 深色 | ✅ 已确认 |
