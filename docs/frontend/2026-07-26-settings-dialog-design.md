# Settings Dialog 视觉设计

> **版本**: 1.0
> **状态**: ✅ 已确认
> **最后更新**: 2026-07-26
> **所属项目**: PhotoPipeline 界面全面重设计
> **设计语言**: Fluent 2 深色主题

---

## 1. 组件概述

Settings Dialog 是 PhotoPipeline 的全局设置对话框，通过 TitleBar 的 ⚙ 按钮打开。它是一个模态对话框，包含 4 个选项卡（General / Backend / Output / Advanced），覆盖应用的所有配置项。

```
┌──────────────────────── Settings ──────────────────── ✕ ─┐
│                                                            │
│  [General]  [Backend]  [Output]  [Advanced]               │
│                                                            │
│  ┌─ Interface ───────────────────────────────────────────┐ │
│  │  Theme          [Dark ▾]                               │ │
│  │  Language       [English ▾]                            │ │
│  │  Debounce (ms)  [300]                                  │ │
│  │  └─ Delay before applying parameter changes...         │ │
│  ├─ Cache ───────────────────────────────────────────────┤ │
│  │  Thumbnail Cache  [512] MB                            │ │
│  │  Preview Cache    [2048] MB                           │ │
│  │  Auto Clear       [═══●══════] Clear cache on exit    │ │
│  └──────────────────────────────────────────────────────┘ │
│                                                            │
│           [Reset]         [Cancel]    [Save]               │
└────────────────────────────────────────────────────────────┘
```

---

## 2. 布局结构

```
┌─── TitleBar ──────────────────────────────────────────────┐ 44px
│  "Settings"                            [✕]               │
├─── Tabs ──────────────────────────────────────────────────┤ auto
│  [General] [Backend] [Output] [Advanced]                 │
├─── Body (scrollable, flex: 1) ────────────────────────────┤ flex: 1
│  ┌── Form Section ──────────────────────────────────────┐│
│  │  ┌─ Form Row ───────────────────────────────────┐   ││
│  │  │  标签 (140px)  │  控件                        │   ││
│  │  └──────────────────────────────────────────────┘   ││
│  │  说明文字 (9px)                                      ││
│  └──────────────────────────────────────────────────────┘│
├─── Footer ───────────────────────────────────────────────┤ auto
│  [Reset]            [Cancel]  [Save]                    │
└──────────────────────────────────────────────────────────┘
```

---

## 3. 视觉规格

### 3.1 对话框

| 属性 | 值 |
|------|-----|
| 宽度 | 640px |
| 最大高度 | 560px |
| 圆角 | 12px (`--radiusXLarge`) |
| 阴影 | `0 16px 64px rgba(0,0,0,0.6)` |
| 背景 | `--neutralBg2` (#1f1f1f) |
| 边框 | 1px solid `--neutralStroke1` |
| Overlay | `rgba(0,0,0,0.55)`, 覆盖全屏 |

### 3.2 TitleBar

| 属性 | 值 |
|------|-----|
| 高度 | 44px |
| 内边距 | 0 24px |
| 标题 | "Settings" — 13px / font-weight 600 |
| 关闭按钮 | ✕, 28×28px, 圆角 4px, hover → `--neutralBg4` |

### 3.3 Tabs

| 属性 | 值 |
|------|-----|
| 内边距 | 0 24px |
| 底部分隔 | 1px solid --neutralStroke1 |

**Tab 样式**：

| 属性 | 默认 | 悬停 | 激活 |
|------|------|------|------|
| 内边距 | 8px 16px | 8px 16px | 8px 16px |
| 文字色 | --neutralFg3 | --neutralFg1 | --brandFg1 |
| 底部边框 | transparent | transparent | 2px solid --brandFg1 |

**4 个选项卡**：General / Backend / Output / Advanced

### 3.4 Body

| 属性 | 值 |
|------|-----|
| 内边距 | 24px |
| 滚动 | overflow-y: auto, 5px 滚动条 |

**Form Section**：

| 属性 | 值 |
|------|-----|
| 分组标题 | 10px uppercase, --neutralFg3, 底部分隔线 |
| 底部间距 | 24px |

**Form Row**：

| 属性 | 值 |
|------|-----|
| 布局 | flex, gap 16px |
| 底部间距 | 12px |
| 标签宽度 | 140px, text-align: right, 12px, --neutralFg2 |
| 控件高度 | 30px |
| 说明文字 | 9px, --neutralFg4, margin-left: 156px, margin-top: -4px |

### 3.5 Footer

| 属性 | 值 |
|------|-----|
| 布局 | flex, justify-content: flex-end |
| 内边距 | 12px 24px |
| 按钮间距 | 8px |

**按钮**：

| 按钮 | 样式 | 行为 |
|------|------|------|
| Reset | `btn--s` | 恢复所有设置为默认值 |
| Cancel | 默认 `btn` | 放弃修改并关闭 |
| Save | `btn--p` (brand) | 保存修改并关闭 |

---

## 4. 选项卡内容

### 4.1 General

| 分组 | 字段 | 控件 | 说明 |
|------|------|------|------|
| Interface | Theme | Enum: Dark / Light / System | 界面主题 |
| Interface | Language | Enum: English / 中文 / 日本語 | 界面语言 |
| Interface | Debounce (ms) | Number | 参数变更防抖延迟 |
| Cache | Thumbnail Cache | Number + "MB" | 缩略图缓存上限 |
| Cache | Preview Cache | Number + "MB" | 预览缓存上限 |
| Cache | Auto Clear | Switch | 退出时自动清空缓存 |

### 4.2 Backend

| 分组 | 字段 | 控件 | 说明 |
|------|------|------|------|
| Engine | RAW Engine | Enum: libraw / rawspeed | RAW 解码引擎 |
| Resources | Worker Threads | Number | 并行处理线程数 |
| Resources | Memory Budget | Number + "MB" | 内存使用上限 |
| GPU | GPU Acceleration | Switch | GPU 加速开关 |

### 4.3 Output

| 分组 | 字段 | 控件 | 说明 |
|------|------|------|------|
| Format | Default Format | Enum: JPEG / PNG / TIFF / JXL / AVIF / HEIF | 默认输出格式 |
| Encoder | JXL Effort | Number (1-9) | JPEG XL 编码努力值 |
| Encoder | AVIF Quality | Slider (0-100) | AVIF 编码质量 |
| Encoder | JPEG Quality | Slider (0-100) | JPEG 编码质量 |
| Directory | Output Path | Path Input | 默认输出目录 |

### 4.4 Advanced

| 分组 | 字段 | 控件 | 说明 |
|------|------|------|------|
| API Keys | GPS Provider | Text Input | GPS 坐标服务 API Key |
| Plugins | Plugin Directory | Path Input | 外部插件加载目录 |
| Logging | Log Level | Enum: Debug / Info / Warn / Error | 日志等级 |
| Logging | Max Log Size | Number + "MB" | 日志文件大小上限 |

---

## 5. 组件层级

```
<SettingsDialog>                    # 模态对话框
│
├── Overlay                         # rgba(0,0,0,0.55)
│
├── Dialog                          # 640px 容器
│   ├── TitleBar                    # "Settings" + ✕
│   ├── TabBar                      # 4 选项卡导航
│   │   ├── Tab "General"
│   │   ├── Tab "Backend"
│   │   ├── Tab "Output"
│   │   └── Tab "Advanced"
│   ├── Body (scrollable)           # 表单内容区
│   │   ├── FormSection × N         # 分组
│   │   │   ├── SectionHeader
│   │   │   └── FormRow × N         # 标签 + 控件 + 说明
│   │   │       ├── Label (140px)
│   │   │       ├── Control (input/select/switch)
│   │   │       └── Description
│   │   └── ...
│   └── Footer                      # Reset + Cancel + Save
└── [关闭行为]                       # 点击 Overlay / ✕ / Cancel 关闭
```

---

## 6. 交互行为

| 操作 | 响应 |
|------|------|
| 点击 ⚙ (TitleBar) | 打开 Settings Dialog |
| 切换 Tab | 切换显示对应设置分组 |
| 编辑字段 | 自动标记为 dirty（未保存状态） |
| 点击 Save | 保存设置 + 关闭对话框 |
| 点击 Cancel | 放弃未保存修改 + 关闭 |
| 点击 Reset | 恢复所有字段为默认值 |
| 点击 ✕ 或 Overlay | 同 Cancel（如有未保存修改则提示确认） |

---

## 7. 设计确认记录

| 项目 | 决策 | 状态 |
|------|------|------|
| 对话框宽度 | 640px | ✅ 已确认 |
| 最大高度 | 560px（可滚动） | ✅ 已确认 |
| Tabs | General / Backend / Output / Advanced | ✅ 已确认 |
| Form 布局 | 140px 标签 + 控件 + 9px 说明 | ✅ 已确认 |
| Footer | Reset + Cancel + Save | ✅ 已确认 |
| Overlay | rgba(0,0,0,0.55) | ✅ 已确认 |
| 模态行为 | 点击 Overlay/✕/Cancel 关闭 | ✅ 已确认 |
| 视觉风格 | Fluent 2 深色 | ✅ 已确认 |
