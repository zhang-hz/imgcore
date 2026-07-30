# DAG Editor 视觉设计

> **版本**: 1.0
> **状态**: ✅ 已确认
> **最后更新**: 2026-07-26
> **所属项目**: PhotoPipeline 界面全面重设计
> **设计语言**: Fluent 2 深色主题
> **技术实现**: React Flow 12 + SVG

---

## 1. 组件概述

DAG Editor（管线编辑器）位于 Develop 模式的中央内容区上半部分，是 PhotoPipeline 的核心编辑视图。用户通过拖拽 PluginBrowser 中的插件卡片到画布上创建节点，连接节点形成图像处理管线，实时预览处理效果。

```
┌─── PIPELINE ┃ ↩ Undo | ↪ Redo | ✕ Delete ┃ Validate | Auto Layout ┃ + | − | Fit │ Zoom: 120% ──┐
│                                                                                                    │
│  ┌──────────┐     ┌────────────┐     ┌───────────┐                                               │
│  │raw_input │────→│ transform  │────→│ai_denoise │                                               │
│  │ ● auto 3 │     │ ●          │     │ ◌ proc    │                                               │
│  └──────────┘     └────────────┘     └───────────┘                                               │
│                         │                    │                                                    │
│                         │     ┌──────────────┘                                                    │
│                         ▼     ▼                                                                    │
│                    ┌────────────┐     ┌───────────┐                                               │
│                    │ colorspace │────→│jxl_encoder│                                               │
│                    │ ●          │     │ ●         │                                               │
│                    └────────────┘     └───────────┘                                               │
│                                                                                        ┌──┐      │
│                                                                                        │MM│      │
│                                                                                        └──┘      │
└────────────────────────────────────────────────────────────────────────────────────────────────────┘
```

---

## 2. 布局结构

```
┌─── 工具栏 (单行, ~36px) ──────────────────────────────────────────────────┐
│ PIPELINE ┃ Undo | Redo | Delete ┃ Validate | Auto Layout ┃ + | − | Fit │ Zoom │
├────────────────────────────────────────────────────────────────────────────┤
│                                                                            │
│                    DAG Canvas (flex: 1, 网格背景)                          │
│                                                                            │
│   节点 + 边 + MiniMap + 右键菜单                                           │
│                                                                            │
│                                                                            │
└────────────────────────────────────────────────────────────────────────────┘
```

**位置**：Develop 模式 → Content 区上半部分，下方与 Preview Canvas 通过 4px 拖拽手柄分割。

---

## 3. 视觉规格

### 3.1 工具栏

| 属性 | 值 |
|------|-----|
| 高度 | ~36px |
| 内边距 | 6px 12px |
| 背景 | `--neutralBg2` (#1f1f1f) |
| 底部分隔线 | 1px solid --neutralStroke1 |

**按钮分组**：

| 分组 | 按钮 | 说明 |
|------|------|------|
| 标题 | `PIPELINE` | 10px uppercase, --neutralFg3 |
| 编辑 | ↩ Undo / ↪ Redo / ✕ Delete | DAG 编辑操作 |
| 验证 | ✓ Validate / ⊞ Auto Layout | 管线验证与自动布局 |
| 缩放 | 🔍+ / 🔍− / ⊞ Fit | 画布缩放控制 |
| 状态 | `Zoom: 120%` | 右对齐，当前缩放比 |

> 所有按钮使用 `btn--s` 样式（透明背景，悬停 `--neutralBg3`）。

### 3.2 DAG 画布

| 属性 | 值 |
|------|-----|
| 背景 | `--neutralBg1` (#141414) |
| 网格线 | `rgba(255,255,255,0.015)` 1px, 32×32px |
| 交互 | 缩放 (滚轮) / 平移 (中键/空格+拖拽) / 框选 / 拖放 |
| 接受拖放 | 从 PluginBrowser 拖入创建新节点 |

### 3.3 DagNode

| 属性 | 值 |
|------|-----|
| 最小宽度 | 136px |
| 内边距 | 8px 14px 8px 18px |
| 圆角 | 8px (--radiusLarge) |
| 阴影 | 0 2px 8px rgba(0,0,0,0.3) |
| 背景 | --neutralBg2 |

**状态样式**：

| 状态 | 边框 | 阴影 |
|------|------|------|
| 默认 | 1.5px solid --neutralStroke2 (#4a4a4a) | 0 2px 8px rgba(0,0,0,0.3) |
| 悬停 | 1.5px solid --neutralFg4 | 同上 |
| 选中 (sel) | 1.5px solid --brandFg1 | 0 0 0 3px rgba(71,158,245,0.12), 0 4px 16px rgba(0,0,0,0.4) |
| 禁用 | 默认样式 | opacity: 0.4 |

**内部元素**：

| 元素 | 位置 | 规格 |
|------|------|------|
| 图标点 (dn-icon) | 名称左侧 | 10×10px, 类别色, 圆角 3px |
| 名称 (dn-name) | 图标右侧 | 12px / font-weight 600 |
| 类型 (dn-type) | 名称下方 | 9px / --neutralFg4, padding-left: 16px |
| Badge | 右上角 | 7px / --brandFg1 / rgba(71,158,245,0.12) 背景 |
| 状态点 | 右下角 | 7×7px 圆点 |

**状态点**：

| 状态 | 色值 | 动画 |
|------|------|------|
| ✅ 成功 (ok) | --successFg (#54b054) | 无 |
| 🔄 计算中 (proc) | --brandFg1 (#479ef5) | pulse 1s 无限循环 |
| ❌ 错误 (err) | --dangerFg (#d13447) | 无 |

**端口 (Port)**：

| 类型 | 位置 | 样式 |
|------|------|------|
| 输入 (dport--i) | 左侧, vertical center | 12×12px, 2px solid --successFg, background: --neutralBg2 |
| 输出 (dport--o) | 右侧, vertical center | 12×12px, 2px solid --brandFg1, background: --neutralBg2 |
| 悬停 | — | transform: scale(1.2), cursor: crosshair |

### 3.4 DagEdge（连线）

| 属性 | 值 |
|------|-----|
| 线型 | SVG `<path>`, bezier 曲线 |
| 描边色 | --brandFg1 (#479ef5) |
| 描边宽 | 2.5px |
| 透明度 | 0.55 |
| 线帽 | round |
| 计算中 | `stroke-dasharray: 6 3` + dash 动画 0.8s |

### 3.5 MiniMap

| 属性 | 值 |
|------|-----|
| 尺寸 | 130×80px |
| 位置 | 画布右下角, bottom 12px, right 12px |
| 背景 | rgba(0,0,0,0.5) |
| 边框 | 1px solid --neutralStroke1 |
| 圆角 | 5px |
| 节点缩略 | 16×10px 矩形, --neutralBg4 |
| 视口框 | 1px solid --brandFg1 + 6% bg |

**交互**：拖拽视口框平移画布 / 点击跳转。

---

## 4. 组件层级

```
<Content>                         # Content 区上半部分
│
├── <PipelineToolbar>             # 工具栏（单行）
│   ├── 标题 "PIPELINE"
│   ├── 编辑: Undo / Redo / Delete
│   ├── 验证: Validate / Auto Layout
│   ├── 缩放: Zoom+ / Zoom- / Fit
│   └── 状态: "Zoom: 120%"
│
├── <PipelineEditor>              # ReactFlow 容器 (flex: 1)
│   ├── <ReactFlow>               # 核心画布
│   │   ├── <Background>          # 网格背景 @ xyflow
│   │   ├── <DagNode> × N        # 自定义节点
│   │   │   ├── 图标点
│   │   │   ├── 名称
│   │   │   ├── 类型
│   │   │   ├── Badge
│   │   │   ├── 状态点
│   │   │   ├── 输入端口
│   │   │   └── 输出端口
│   │   ├── <DagEdge> × N        # 自定义边
│   │   └── <MiniMap>             # 缩略图导航
│   ├── <Controls>                # 默认缩放控件（可选）
│   └── <ContextMenu>             # 右键菜单
│
└── [拖拽分割线 4px]              # 与 Preview Canvas 分割
```

---

## 5. 右键菜单

| 菜单项 | 操作 |
|--------|------|
| ✏️ Rename | 重命名节点 |
| 📋 Copy | 复制节点 |
| 📄 Duplicate | 复制并粘贴 |
| — | 分隔线 |
| ✓ Validate | 验证该节点 |
| ⏸ Disable | 禁用/启用节点 |
| — | 分隔线 |
| 🗑 Delete | 删除节点/边 |

**样式**：`--neutralBg3` 背景, `--neutralStroke1` 边框, 圆角 6px, 最小宽度 160px, `0 8px 30px rgba(0,0,0,0.6)` 阴影。

---

## 6. 拖放行为

| 阶段 | 表现 |
|------|------|
| 开始拖拽 (PluginBrowser) | 原卡片 opacity: 0.5 |
| 悬停画布 | 画布高亮 + "Drop to add node" 提示 |
| 释放 | 在释放位置创建新节点 |
| 取消 | 拖出画布范围取消 |

---

## 7. 状态矩阵

| 状态 | 触发条件 | UI 表现 |
|------|---------|--------|
| 空画布 | 无节点 | "Drag plugins here" 占位提示 |
| 编辑 | 拖拽/连线/选择 | 节点正常显示 |
| 节点选中 | 单击节点 | 蓝色边框 + 3px 外发光 + 右侧面板显示参数 |
| 多选 | 框选 / Ctrl+单击 | 多节点蓝色边框 |
| 计算中 | 点击 Run | 节点状态点脉冲动画 + 边虚线流动 |
| 计算完成 | 管线执行完毕 | 所有节点绿点 |
| 计算错误 | 节点处理失败 | 错误节点红点 |
| 节点禁用 | 右键 → Disable | opacity: 0.4 |
| 拖入中 | 从 PluginBrowser 拖拽 | 画布高亮 |
| 右键菜单 | 右键单击 | 弹出上下文菜单 |
| 验证失败 | 管线不完整 | Validate 按钮变红提示 |

---

## 8. 设计确认记录

| 项目 | 决策 | 状态 |
|------|------|------|
| 工具栏 | 标题 + DAG 功能：Undo/Redo/Delete/Validate/Auto Layout/Zoom | ✅ 已确认 |
| 标题位置 | 工具栏同一行，与操作按钮 ┃ 分隔 | ✅ 已确认 |
| 去掉非 DAG 功能 | 无 Save/Load/Run/Cancel | ✅ 已确认 |
| 节点样式 | 136px min, --neutralBg2, 1.5px 边框, 8px 圆角 | ✅ 已确认 |
| 节点选中 | --brandFg1 边框 + 3px 外发光 | ✅ 已确认 |
| 端口 | 输入绿 / 输出蓝, 12×12px, hover scale(1.2) | ✅ 已确认 |
| 状态点 | 绿(ok) / 蓝脉冲(proc) / 红(err) | ✅ 已确认 |
| 边 | SVG bezier, 2.5px, 55% opacity, 计算中虚线动画 | ✅ 已确认 |
| MiniMap | 130×80px, 右下角 | ✅ 已确认 |
| 画布网格 | 32×32px, rgba(255,255,255,0.015) | ✅ 已确认 |
| 视觉风格 | Fluent 2 深色 | ✅ 已确认 |
