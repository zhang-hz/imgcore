# Batch Components 视觉设计

> **版本**: 1.0
> **状态**: ✅ 已确认
> **最后更新**: 2026-07-26
> **所属项目**: PhotoPipeline 界面全面重设计
> **设计语言**: Fluent 2 深色主题

---

## 1. 组件概述

Batch 模式是 PhotoPipeline 的批量处理视图，采用三栏布局。用户将文件队列提交后，在中栏监控处理进度，右栏配置批处理参数。

```
┌─── TitleBar ─────────────────────────────────────────────────────────────┐
│ ◆ PhotoPipeline       [Library] [Develop] [Batch]                       │
│                                                                          │
│ ┌─── QUEUE ─────┐ ┌─── PROGRESS ─────────────────┐ ┌─── BATCH SETTINGS ┐ │
│ │               │ │ [▶ Start][⏸ Pause][■ Stop]   │ │                   │ │
│ │ DSC_0034 ▶▶  │ │ ┌──┐ ┌──┐ ┌──┐ ┌──┐          │ │ Concurrency   4  │ │
│ │ PANO_001 ✓   │ │ │1 │ │1 │ │1 │ │3 │          │ │ Retry        3   │ │
│ │ IMG_8821 ✗   │ │ └──┘ └──┘ └──┘ └──┘          │ │ On Error Pause▾ │ │
│ │ night_012    │ │ ████████░░ 33%                 │ │                   │ │
│ │ macro_03     │ │ 2/6 · ⏱ 00:01:23 · ETA ...   │ │ Preset Default▾  │ │
│ │              │ │ ■■■■░░░░ 管线阶段              │ │                   │ │
│ │              │ │ 📋 时间线日志                   │ │ [Apply to All]   │ │
│ └──────────────┘ └───────────────────────────────┘ └───────────────────┘ │
├───────────────────────── StatusBar ──────────────────────────────────────┤
└──────────────────────────────────────────────────────────────────────────┘
```

---

## 2. 布局结构

| 栏 | 宽度 | 角色 |
|:--:|:----:|------|
| **左 · 队列** | ~35% | 文件列表 + 状态指示，无控制按钮 |
| **中 · 进度** | flex: 1 | 控制按钮 + 统计卡片 + 进度条 + 阶段 + 日志 |
| **右 · 参数** | ~25% | 批处理过程参数 + 预设选择 |

---

## 3. 视觉规格

### 3.1 各栏通用

| 属性 | 值 |
|------|-----|
| Header 高度 | 32px |
| Header 样式 | uppercase 10px, --neutralFg3, --neutralBg2 背景 |
| 底部分隔 | 1px solid --neutralStroke1 |

### 3.2 左栏 · 队列

**Header**：`"QUEUE · 6 files"`

**队列项 (QueueItem)**：

| 属性 | 值 |
|------|-----|
| 内边距 | 6px 8px |
| 圆角 | 4px |
| 间距 | 1px |
| 当前处理项 | `rgba(71,158,245,0.06)` 背景 + `--brandFg1` 边框 |

**状态指示**：

| 状态 | 圆点 | 进度条 | 符号 |
|------|------|--------|------|
| 处理中 (processing) | `--brandFg1` 蓝 | 渐变蓝→绿 | 百分比 |
| 成功 (success) | `--successFg` 绿 | 100% 绿 | ✓ |
| 失败 (error) | `--dangerFg` 红 | 100% 红 | ✗ |
| 等待 (pending) | `--neutralFg4` 灰 | 0% | — |

**进度条规格**：44×4px, `--neutralBg4` 轨道, 圆角 2px。

### 3.3 中栏 · 进度

**Header**：`"PROGRESS"` + 行内控制按钮

**控制按钮**：

| 按钮 | 样式 | 说明 |
|------|------|------|
| ▶ Start | `btn--p` (brand 蓝) | 启动批处理 |
| ⏸ Pause | `btn--s` | 暂停批处理 |
| ■ Stop | `btn--s` + danger 色 | 停止并清空 |

**统计卡片 (StatCard)**：

| 属性 | 值 |
|------|-----|
| 布局 | flex, 4 格 |
| 背景 | `--neutralBg1` |
| 圆角 | 4px |
| 数值 | 13px / font-weight 600 |
| 标签 | 7px / --neutralFg4 |

**四种统计**：Completed (绿) / Processing (蓝) / Failed (红) / Pending (灰)

**总进度条**：

| 属性 | 值 |
|------|-----|
| 高度 | 5px |
| 轨道 | --neutralBg4 |
| 圆角 | 3px |
| 填充 | `linear-gradient(90deg, --brandFg1, --successFg)` |
| 过渡动画 | width 0.5s |

**计时信息**：`"2 / 6 files"` — `"⏱ 00:01:23 · ETA 00:02:47"`

**分阶段进度**：4 段管线阶段指示条，显示当前处理到哪个阶段：

| 阶段色 | 含义 |
|--------|------|
| `--successFg` 绿 | 已完成 |
| `--brandFg1` 蓝 | 处理中 |
| `--neutralBg4` 灰 | 待处理 |

**时间线日志 (Timeline)**：

| 属性 | 值 |
|------|-----|
| 左侧线 | 1px solid --neutralStroke1, 7px 偏移 |
| 圆点 | 7×7px, 彩色 |
| 时间戳 | 8px mono, --neutralFg4, 48px 宽 |
| 文字 | 9px, --neutralFg2 |

### 3.4 右栏 · 批处理参数

**Header**：`"BATCH SETTINGS"`

**过程参数**：

| 参数 | 控件 | 说明 |
|------|------|------|
| Concurrency | Number | 同时处理文件数，默认 4 |
| Retry | Number | 失败后重试次数，默认 3 |
| Retry Delay | Number | 重试间隔秒数，默认 5s |
| On Error | Enum | continue / pause(默认) / skip |

**管线设置**：

| 参数 | 控件 | 说明 |
|------|------|------|
| Preset | Enum | 选择管线预设（Default / High Quality / Web Export） |
| Override | Enum | 覆盖层级（None / Template / Group） |

**Apply to All 按钮**：全宽, `--brandFg1` 边框 + 文字, 透明背景。

---

## 4. 组件层级

```
<BatchView>                        # Batch 模式根组件
│
├── <BatchQueue> (左, 35%)         # 队列面板
│   ├── Header "QUEUE · 6 files"
│   └── QueueList (scrollable)
│       ├── QueueItem × N          # 文件行
│       │   ├── StatusDot          # 蓝/绿/红/灰
│       │   ├── FileName
│       │   ├── ProgressBar        # 44×4px
│       │   └── StatusSymbol       # % / ✓ / ✗
│       └── [空态]
│
├── <BatchProgress> (中, flex:1)   # 进度面板
│   ├── Header "PROGRESS"
│   │   └── Controls: Start / Pause / Stop
│   ├── StatCards                  # 4 格统计
│   ├── TotalProgressBar           # 渐变进度条
│   ├── TimerInfo                  # 已用时间 + ETA
│   ├── StageProgress              # 分阶段指示
│   └── TimelineLog                # 时间线日志
│
├── <BatchParams> (右, 25%)        # 参数面板
│   ├── Header "BATCH SETTINGS"
│   ├── ProcessParams              # Concurrency / Retry / On Error
│   ├── PipelineSettings           # Preset / Override
│   └── ApplyButton                # Apply to All
│
└── [空态]                          # 无文件时引导
```

---

## 5. 状态矩阵

| 状态 | 触发条件 | 队列（左） | 进度（中） | 参数（右） |
|------|---------|-----------|-----------|-----------|
| **空态** | 无文件 | — | "No files in batch queue" 引导 | — |
| **队列就绪** | 文件已添加，未开始 | 列表显示，全部灰点 | ▶ Start 可点击，0% | 参数可编辑 |
| **处理中** | 点击 Start | 当前项蓝点 + 进度条增长 | Start→Pause, 统计更新 + 日志追加 | 参数锁定（只读） |
| **暂停** | 点击 Pause | 当前项保持 | Pause→Resume | 参数锁定 |
| **完成** | 全部处理结束 | 全部绿点 100% | Completed + 最终统计 | 可编辑 |
| **部分失败** | 部分文件出错 | 红点 + 绿点混合 | Failed 计数 + 可重试 | 可编辑 |
| **停止** | 点击 Stop | 全部清空 | 回到空态 | 重置 |

---

## 6. 交互行为

| 操作 | 响应 |
|------|------|
| ▶ Start | 启动批处理，按钮变为 ⏸，参数锁定 |
| ⏸ Pause | 暂停处理，按钮变为 ▶ Resume |
| ■ Stop | 停止并清空队列 |
| 点击队列项 | 在右栏显示该文件的详细状态 |
| 进度条更新 | 实时动画更新 |

---

## 7. 设计确认记录

| 项目 | 决策 | 状态 |
|------|------|------|
| 布局 | 三栏：队列 + 进度 + 参数 | ✅ 已确认 |
| 控制按钮位置 | 中栏 Progress Header 行内 | ✅ 已确认 |
| 左栏 | 纯文件列表 + 状态（无控制按钮） | ✅ 已确认 |
| Preset | 右栏 Batch Settings 中 | ✅ 已确认 |
| 进度统计 | 4 格统计卡片：完成/处理中/失败/待定 | ✅ 已确认 |
| 总进度条 | 渐变蓝→绿，5px 高 | ✅ 已确认 |
| 分阶段进度 | 4 段管线阶段指示 | ✅ 已确认 |
| 时间线日志 | 带时间戳的事件流 | ✅ 已确认 |
| 批处理参数 | Concurrency / Retry / On Error | ✅ 已确认 |
| 空态 | "No files in batch queue" 引导 | ✅ 已确认 |
| 视觉风格 | Fluent 2 深色 | ✅ 已确认 |
