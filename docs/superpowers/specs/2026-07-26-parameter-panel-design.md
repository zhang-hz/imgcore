# ParameterPanel 视觉设计

> **版本**: 1.0
> **状态**: ✅ 已确认
> **最后更新**: 2026-07-26
> **所属项目**: PhotoPipeline 界面全面重设计
> **设计语言**: Fluent 2 深色主题
> **驱动方式**: JSON Schema 驱动控件渲染

---

## 1. 组件概述

ParameterPanel 位于 Develop 模式的右侧面板，默认宽度 440px（可调 280–600px）。当用户在 DAG Editor 中选中一个节点时，该面板显示对应插件的参数控件，支持 4 级覆盖层级编辑、参数折叠分组和表达式编辑。

```
┌─── PLUGIN DETAILS · transform ─────────────────────┐
├── All(12) | Template(3) | High ISO(2) | DSC_0034 ──┤
├── ┌──────┐                                          │
│   │  🔄 │ Transform                                  │
│   │      │ transform                                 │
│   └──────┘ [Transform] [resize] [rotate]            │
├── Resize, rotate, and flip images...                │
├── ▼ Resize                      [inherited] ───────┤
│   Width  ──●───────── 1920px               ○       │
│   Height ──●───────── 1080px               ○       │
│   Filter [Lanczos3 ▾]                       ○       │
├── ▼ Denoise                   [values vary] ───────┤
│   Strength ──●───────── vary                ●       │
│   3 images differ: 0.3, 0.8, 0.9                   │
│   [Unify] [Clear]                                    │
├── ▶ Crop (collapsed)              [inherited] ─────┤
├── 𝑓 Expression                                      │
│   clamp(iso / 12800, 0, 1)                          │
└──────────────────────────────────────────────────────┘
```

---

## 2. 组件层级

```
<ParameterPanel>                    # 右侧面板容器
│
├── <PanelHeader>                   # "PLUGIN DETAILS · transform"
│
├── <ContextBar>                    # 4 级覆盖层级切换
│   ├── All (12)
│   ├── Template (3)
│   ├── High ISO (2)
│   └── DSC_0034
│
├── <PluginHeader>                  # 选中插件信息
│   ├── PluginIcon                  # 40×40px, 类别色
│   ├── PluginName                  # 显示名称
│   ├── PluginId                    # 唯一标识 (mono)
│   └── PluginTags                  # 类别 + 功能标签
│
├── <PluginDescription>             # 插件功能说明文字
│
└── <ControlPanel>                  # 可滚动参数容器 (flex: 1)
    ├── <ParamSection> × N          # 参数分组（可折叠）
    │   ├── SectionHeader           # 标题 + caret + badge
    │   └── ParamRow × N            # 单行参数
    │       ├── ParamLabel          # 标签（90px, right-align）
    │       ├── Widget              # Schema 驱动控件
    │       ├── OverrideDot         # 覆盖状态指示
    │       └── Description         # 参数说明（可选）
    ├── <ExpressionEditor>          # 表达式输入
    └── <AuxView>                   # 辅助视图（直方图/曲线等）
```

---

## 3. 视觉规格

### 3.1 Panel 整体

| 属性 | 值 |
|------|-----|
| 默认宽度 | 440px |
| 可调范围 | 280–600px（4px 拖拽分割） |
| 背景色 | `--neutralBg2` (#1f1f1f) |
| 左侧分隔 | `1px solid --neutralStroke1` |
| 折叠态 | 12px 窄条 + ≡ 图标 |

### 3.2 PanelHeader

| 属性 | 值 |
|------|-----|
| 高度 | 32px |
| 内边距 | 0 16px |
| 标题 | "PLUGIN DETAILS" — 10px uppercase, --neutralFg3 |
| 子标题 | 插件 ID — 9px, --neutralFg4, 右对齐 |
| 背景 | --neutralBg2 |
| 底部分隔 | 1px solid --neutralStroke1 |

### 3.3 ContextBar（四级覆盖）

| 属性 | 值 |
|------|-----|
| 布局 | flex, gap 0 |
| 内边距 | 0 8px |
| 背景 | --neutralBg2 |
| 底部分隔 | 1px solid --neutralStroke1 |

**Tab 样式**：

| 属性 | 默认 | 悬停 | 激活 |
|------|------|------|------|
| 内边距 | 6px 12px | 6px 12px | 6px 12px |
| 文字色 | --neutralFg2 | --neutralFg1 | --brandFg1 |
| 底部边框 | transparent | transparent | 2px solid --brandFg1 |
| 背景 | transparent | --neutralBg3 | transparent |

**层级含义**：

| 层级 | 说明 |
|------|------|
| All | 查看和编辑所有层级的最终值 |
| Template | 模板级别的参数覆盖 |
| Group | 当前分组级别的覆盖 |
| Image | 当前图片级别的覆盖（最细粒度） |

### 3.4 PluginHeader

| 属性 | 值 |
|------|-----|
| 内边距 | 16px (--spacingL) |
| 布局 | flex, gap 16px |
| 底部分隔 | 1px solid --neutralStroke1 |

| 元素 | 规格 |
|------|------|
| 图标 | 40×40px, 圆角 4px, 类别色 12% 透明度背景 |
| 名称 | 13px / font-weight 600 |
| ID | 10px, `--fontFamilyMono`, --neutralFg4 |
| 标签 | 8px, 圆角 2px, 类别/功能标签 |
| 描述 | 12px, --neutralFg2, line-height: 1.5 |

### 3.5 ParamSection（参数分组）

| 属性 | 值 |
|------|-----|
| 底部分隔 | 1px solid --neutralStroke1 |

**SectionHeader**：

| 元素 | 说明 |
|------|------|
| 内边距 | 8px 16px |
| Caret | ▼ 展开 / ▶ 折叠, 7px, --neutralFg3 |
| 标题 | 12px / font-weight 600 |
| Badge | `inherited` / `values vary` / `override` |

**Badge 样式**：

| Badge | 背景 | 文字色 |
|-------|------|--------|
| inherited | --neutralBg4 | --neutralFg3 |
| values vary | rgba(213,153,0,0.08) | --warningFg |
| override | rgba(213,153,0,0.08) | --warningFg |

### 3.6 ParamRow

| 属性 | 值 |
|------|-----|
| 布局 | flex, gap 8px |
| 底部间距 | 8px (--spacingS) |
| 标签宽度 | 90px, text-align: right, 12px |
| 说明文字 | 8px, --neutralFg4, margin-left: 98px |

**OverrideDot 三态**：

| 状态 | 样式 | 色值 |
|------|------|------|
| inherited | 空心圆 | 1.5px solid --neutralStroke2 |
| override | 实心圆 | --warningFg (#d59900) |
| expression | 实心圆 | --expressionFg (#b084f4) |

### 3.7 控件 Widget

| Widget 类型 | 控件 | 说明 |
|-------------|------|------|
| Slider | `<input type="range">` 自定义滑块 | 16px 圆形 thumb, --brandFg1 |
| Number | 数字输入框 | --neutralBg1 背景 |
| Enum | `<select>` 下拉 | 28px 高度 |
| Bool | 自定义 Switch | 34×18px, 蓝色激活 |
| Color | 色块 + 拾色器 | — |
| Path | 路径输入 + 文件选择器 | — |
| Curve | Canvas 曲线编辑器 | — |

**Slider 规格**：

| 属性 | 值 |
|------|-----|
| 轨道高 | 4px, --neutralStroke2, 圆角 2px |
| Thumb | 16×16px, --brandFg1, 圆形, 2px 白边 |
| 值标签 | 38px 宽, monospace, right-align |
| 单位后缀 | 9px, --neutralFg4 |

### 3.8 ExpressionEditor

| 属性 | 值 |
|------|-----|
| 背景 | `rgba(176,132,244,0.04)` |
| 边框 | `1px solid rgba(176,132,244,0.15)` |
| 圆角 | 8px (--radiusLarge) |
| 输入框 | 透明背景, `--fontFamilyMono` |
| 预览 | 8px, --neutralFg4, 等宽字体 |

---

## 4. 状态矩阵

| 状态 | 触发条件 | UI 表现 |
|------|---------|--------|
| **空态** | 未选中任何节点 | "Select a node to edit" 居中占位 |
| **参数显示** | 选中一个节点 | 完整 PluginHeader + ControlPanel |
| **参数编辑** | 操作滑块/输入/下拉 | 实时更新值 |
| **覆盖态** | 参数值被覆盖 | OverrideDot 黄色 + "values vary" badge |
| **表达式** | 使用表达式 | 表达式输入框 + 紫色 OverrideDot |
| **多选** | 多节点选中 | "--" 占位 + "values vary" 提示 |
| **折叠** | 点击 Section 标题 | 折叠/展开参数组 |
| **无参数** | 节点无参数 schema | "No parameters" 提示 |

---

## 5. 设计确认记录

| 项目 | 决策 | 状态 |
|------|------|------|
| 默认宽度 | 440px（可调 280–600px） | ✅ 已确认 |
| Header 样式 | "PLUGIN DETAILS" + 插件 ID，32px，与其他面板一致 | ✅ 已确认 |
| ContextBar | 4 层级：All / Template / Group / Image | ✅ 已确认 |
| PluginHeader | 40×40px 图标 + 名称 + ID + 标签 + 描述 | ✅ 已确认 |
| ParamSection | 可折叠分组，▶/▼ caret | ✅ 已确认 |
| ParamRow | 90px 右对齐标签 + Widget + OverrideDot | ✅ 已确认 |
| OverrideDot 三态 | inherited(空心) / override(黄) / expression(紫) | ✅ 已确认 |
| Widget | Slider / Number / Enum / Bool / 自定义（Schema 驱动） | ✅ 已确认 |
| ExpressionEditor | 紫色主题，预览值 | ✅ 已确认 |
| 空态 | "Select a node to edit" 引导 | ✅ 已确认 |
| 视觉风格 | Fluent 2 深色 | ✅ 已确认 |
