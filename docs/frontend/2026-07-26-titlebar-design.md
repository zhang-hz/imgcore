# TitleBar 视觉设计

> **版本**: 1.0
> **状态**: ✅ 已确认
> **最后更新**: 2026-07-26
> **所属项目**: PhotoPipeline 界面全面重设计
> **设计语言**: Fluent 2 深色主题

---

## 1. 组件概述

TitleBar 是 PhotoPipeline 的顶层导航组件，高度固定为 44px，横跨整个窗口顶部。它承载了应用品牌标识、视图模式切换、后端连接状态指示、全局设置入口和窗口拖拽功能。

```
┌──────────────────────────────────────────────────────────────────────────┐
│ ◆ PhotoPipeline    [Library] [Develop] [Batch]     ● Connected  ⚙ ─ □ ✕ │
└──────────────────────────────────────────────────────────────────────────┘
```

三种视图模式（Library / Develop / Batch）通过 TitleBar 的 ModeSwitch 切换，**右侧操作区在三模式下保持完全一致**，仅后端连接状态指示器因连接状态不同而变化。

---

## 2. 布局结构

```
┌──── 应用图标 ──── 应用名称 ──── ModeSwitch ──────── Spacer ──── 后端状态 ──── 设置 ──── 窗口控制 ────┐
│    ◆ 24×24      PhotoPipeline  [Lib][Dev][Bch]  flex:1  ● Connected  ⚙    ─  □  ✕  │
└─────────────────────────────────────────────────────────────────────────────────────┘
```

| 段 | 元素 | 说明 |
|----|------|------|
| **左** | 应用图标 + 应用名称 | 品牌标识，拖拽区域起点 |
| **中左** | ModeSwitch 模式切换 | 三模式选择器，标签等宽 72px |
| **中右** | Spacer | flex: 1，自动撑满 |
| **右** | 后端连接状态 + ⚙ 设置 + 窗口控制 | 三模式一致布局 |

---

## 3. 视觉规格

### 3.1 尺寸

| 属性 | 值 | 令牌 |
|------|-----|------|
| 高度 | 44px（固定，不可缩放） | — |
| 左右内边距 | 16px | `--spacingL` |
| 元素间距 | 8px | `--spacingS` |
| 应用图标 | 24×24px | — |
| 标题字号 | 13px / font-weight 600 | `--fontSizeBody2` |

### 3.2 设计令牌

| 属性 | 值 |
|------|-----|
| 背景色 | `--neutralBg1` (#141414) |
| 背景渐变 | `linear-gradient(180deg, rgba(255,255,255,0.02) 0%, transparent 100%)` |
| 底部分隔线 | `1px solid --neutralStroke1` (#383838) |
| 字体族 | `'Segoe UI Variable', 'Segoe UI', system-ui, sans-serif` |
| 拖拽区域 | `data-tauri-drag-region` 属性标记 |
| 文字选中 | `user-select: none`（阻止选中） |

---

## 4. 组件分解

### 4.1 应用图标

| 属性 | 值 |
|------|-----|
| 形状 | 圆角方形（24×24px） |
| 圆角 | 4px（`--radiusMedium`） |
| 背景色 | `--brandFg1` (#479ef5) |
| 图标字符 | ◆ (U+25C6, 黑色菱形) |
| 图标色 | `--neutralBg1` (#141414) |

### 4.2 应用名称

| 属性 | 值 |
|------|-----|
| 文本 | "PhotoPipeline" |
| 字号 | 13px |
| 字重 | 600 (semibold) |
| 颜色 | `--neutralFg1` (#f5f5f5) |
| 字间距 | -0.1px |
| 右间距 | 16px（`--spacingM`） |

### 4.3 ModeSwitch 模式切换

#### 容器

| 属性 | 值 |
|------|-----|
| 布局 | `display: flex`，内嵌三按钮 |
| 背景 | `--neutralBg1` (#141414) |
| 内边距 | 2px（`--spacingXS`） |
| 圆角 | 4px（`--radiusMedium`） |
| 标签间距 | 2px |

#### Tab 标签

| 属性 | 默认 | 悬停 (hover) | 激活 (active) |
|------|------|---------------|---------------|
| 背景 | transparent | `--neutralBg3` (#292929) | `--brandFg1` (#479ef5) |
| 文字色 | `--neutralFg3` (#6e6e6e) | `--neutralFg2` (#adadad) | #ffffff |
| 字重 | 400 | 400 | 500 |
| 最小宽度 | 72px（三标签等宽） | 72px | 72px |
| 水平内边距 | 14px | 14px | 14px |
| 垂直内边距 | 4px | 4px | 4px |
| 圆角 | 2px（`--radiusSmall`） | 2px | 2px |
| 过渡动画 | — | 背景色 120ms | 背景色 120ms |
| 文字对齐 | 居中（`text-align: center`） | 居中 | 居中 |

#### 记忆

| 标签 | 快捷键 | 目标视图组件 |
|------|--------|-------------|
| Library | Ctrl+1 | LibraryView |
| Develop | Ctrl+2 | DevelopView |
| Batch | Ctrl+3 | BatchView |

> 快捷键提示**不显示**在 UI 上，仅在用户手册中记载。

### 4.4 后端连接指示器

| 属性 | 值 |
|------|-----|
| 样式 | 圆点 + 文字 |
| 布局 | flex，gap 5px |
| 内边距 | 4px 8px |
| 圆角 | 2px（`--radiusSmall`） |
| 悬停 | `--neutralBg3` 背景 |

#### 三态

| 状态 | 圆点色 | 文字 | 文字色 |
|------|--------|------|--------|
| 已连接 (Connected) | `--successFg` (#54b054) | "Connected" | `--neutralFg3` |
| 连接中 (Connecting…) | `--warningFg` (#d59900) | "Connecting…" | `--neutralFg3` |
| 断连 (Disconnected) | `--dangerFg` (#d13447) | "Disconnected" | `--dangerFg` |

### 4.5 设置按钮

| 属性 | 值 |
|------|-----|
| 图标 | ⚙ (U+2699) |
| 尺寸 | 32×32px |
| 圆角 | 4px（`--radiusMedium`） |
| 默认色 | `--neutralFg4` (#505050) |
| 悬停背景 | `--neutralBg4` (#333333) |
| 悬停文字色 | `--neutralFg1` (#f5f5f5) |
| 点击行为 | 打开 SettingsDialog（模态） |

### 4.6 窗口控制按钮

| 属性 | 值 |
|------|-----|
| 尺寸 | 32×32px |
| 圆角 | 4px |
| 默认色 | `--neutralFg4` (#505050) |
| 悬停状态 | `--neutralBg4` (#333333) |
| 关闭按钮特殊悬停 | `--dangerFg` (#d13447) 背景 + #fff 文字 |

> 当 `tauri.conf.json` 中 `decorations: true` 时，窗口控制按钮使用 OS 原生装饰，不由 React 渲染。

---

## 5. 状态矩阵

| # | 状态 | 触发条件 | ModeSwitch | 后端指示器 | 设置按钮 |
|---|------|---------|-----------|-----------|---------|
| 1 | **Develop 正常** | 应用启动完成，后端 gRPC 就绪 | Develop 蓝色高亮 | 🟢 Connected | 正常 |
| 2 | **Library 模式** | 用户点击 Library 标签 | Library 蓝色高亮 | 🟢 Connected | 正常 |
| 3 | **Batch 模式** | 用户点击 Batch 标签 | Batch 蓝色高亮 | 🟢 Connected | 正常 |
| 4 | **后端断连** | 后端进程崩溃 / 未响应 | 当前标签保持不变 | 🔴 Disconnected | 正常 |
| 5 | **后端连接中** | 应用启动 / 断线重连 | 当前标签保持不变 | 🟡 Connecting… | 正常 |
| 6 | **设置打开** | 点击 ⚙ 按钮 | 不变 | 不变 | 弹出对话框 |

---

## 6. 交互行为

| 操作 | 响应 | 细节 |
|------|------|------|
| 点击模式标签 | 立即切换视图 | 150ms 淡入淡出动画，视图组件 lazy 加载 |
| 在 TitleBar 拖拽 | 移动窗口 | `data-tauri-drag-region` 属性标记 |
| 双击 TitleBar 空白 | 切换窗口最大化/还原 | OS 原生行为 |
| 悬停后端指示器 | 背景变亮 | `--neutralBg3` 浅色背景 |
| 点击 ⚙ | 打开设置对话框 | 模态对话框，含 4 个选项卡 |
| 悬停/点击窗口按钮 | OS 原生行为 | decorations: true 时由系统处理 |

---

## 7. 设计确认记录

| 项目 | 决策 | 状态 |
|------|------|------|
| 布局结构 | 左(图标+名称) + 中(ModeSwitch) + 右(后端状态+设置+窗口控制) | ✅ 已确认 |
| ModeSwitch 三标签等宽 | min-width: 72px，居中，三按钮宽度一致 | ✅ 已确认 |
| 右侧三模式一致 | Library / Develop / Batch 右侧元素完全相同 | ✅ 已确认 |
| 快捷键提示 | 不在 UI 上显示 | ✅ 已确认 |
| 后端连接状态 | 圆点 + 文字三态：Connected / Connecting… / Disconnected | ✅ 已确认 |
| 设置入口 | ⚙ 按钮，点击弹出 SettingsDialog | ✅ 已确认 |
| 窗口拖拽 | data-tauri-drag-region 整栏拖拽 | ✅ 已确认 |
| 视觉风格 | Fluent 2 深色，--neutralBg1 底色 + 顶部微渐变 | ✅ 已确认 |
