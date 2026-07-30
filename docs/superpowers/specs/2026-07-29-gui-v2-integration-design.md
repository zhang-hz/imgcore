# GUI V2 集成交付设计 — 完整应用打磨方案

> **版本**: 1.1
> **状态**: 设计稿
> **最后更新**: 2026-07-29
> **基于**: GUI V2 集成设计 (2026-07-26) + 系统性修复 Phase 1-4 + 现有前端架构
> **技术栈**: Tauri v2 + React 19 + TypeScript + @fluentui/react-components v9 + React Flow 12 + Zustand 5
> **目标**: 从当前功能完备但零散的状态推进到可交付的桌面应用质量
> **实现形式**: 独立 git worktree 分支开发 → subagent-driven 逐 Task 实现 → Playwright 模拟鼠标点击验证 → PR 合入 main

---

## 目录

1. [当前状态评估](#1-当前状态评估)
2. [推进策略：混合迭代](#2-推进策略混合迭代)
3. [Cycle 1：最小垂直切片](#3-cycle-1最小垂直切片)
4. [Cycle 2：Develop 完整化](#4-cycle-2develop-完整化)
5. [Cycle 3：Library 完整化](#5-cycle-3library-完整化)
6. [Cycle 4：Batch 完整化](#6-cycle-4batch-完整化)
7. [Cycle 5：构建 + CI + 安装包](#7-cycle-5构建--ci--安装包)
8. [Cycle 6：文档 + 打磨](#8-cycle-6文档--打磨)
9. [跨 Cycle 质量红线](#9-跨-cycle-质量红线)
10. [验收标准](#10-验收标准)
11. [工作量估算](#11-工作量估算)

---

## 1. 当前状态评估

### 1.1 已完成

| 层 | 完成度 | 说明 |
|----|--------|------|
| Rust 后端 15 crates | 95% | Buffer/DAG/IO/Color/GPS/Meta/OPs/Plugin/Schema/State/Tasks/Thumb/TUI 全部建成 |
| Tauri 命令层 (57 个) | 100% | files/operators/pipeline/groups/presets/batch/preview/settings/system 完整注册 |
| 事件系统 | 100% | 6 种事件类型：batch_progress/preview_updated/thumbnail_ready/state_changed/settings_changed/log_error |
| 前端路由 | 100% | 3 模式（Library/Develop/Batch）+ AppShell |
| Zustand Store (7 个) | 90% | App/Filmstrip/Pipeline/Batch/Settings/Plugin/Toast + 全部 actions |
| API 适配层 (11 模块) | 100% | client/files/operators/pipeline/groups/presets/batch/preview/settings/system/events |
| 核心组件 | 85% | Filmstrip/Gallery/DAG Editor/Parameter Panel/PluginBrowser/Preview/Batch 组件/Settings/InfoPanel |
| 测试 | 70% | Store 测试覆盖完善中、API 测试就位、E2E 框架已配置 |

### 1.2 待完成

- **端到端链路验证**：Library → Develop → Batch 完整流程尚未正式验证
- **错误处理完备性**：部分组件缺少 Loading/Empty/Error 三态覆盖
- **用户体验打磨**：微交互、动画、过渡、空态提示
- **构建自动化**：CI 流水线、安装包生成
- **文档**：用户文档、架构文档完善
- **性能基线**：未做正式性能测试

---

## 2. 推进策略：混合迭代

### 2.1 核心原则

采用 **垂直切片优先、横向扩展** 的混合迭代策略。先打通一条完整工作流验证集成可行性，然后逐 Cycle 扩展功能深度直至覆盖全部需求。

### 2.2 迭代生命周期

每个 Cycle 的内部节奏一致：

```
Cycle N
  ├── Day 1-2: 功能实现 & 集成
  ├── Day 3:   测试覆盖（单元 + 集成 + 该 cycle 的 E2E）
  ├── Day 4:   文档更新 + 修复
  └── Day 5:   验收 & 回归
```

### 2.3 六个 Cycle 总览

| Cycle | 名称 | 范围 | 关键交付物 |
|-------|------|------|-----------|
| **1** | 最小垂直切片 | Library 选片 → Develop 调 exposure → Batch 导出 JPEG | 第一条完整连通的工作流 |
| **2** | Develop 完整化 | 完整 DAG 编辑 + 全部 Widget + 多算子 + Preview 增强 | 可用的 Develop 调色工作台 |
| **3** | Library 完整化 | 分组/筛选/排序/多选/Info面板/缩略图系统 | 可用的 Library 资产管理 |
| **4** | Batch 完整化 | 队列管理/实时进度/日志/参数覆写 | 可用的 Batch 批量导出 |
| **5** | 构建 + CI + 安装包 | 构建脚本/CI 流水线/跨平台安装包 | 可分发安装包 |
| **6** | 文档 + 打磨 | 用户文档/架构文档/错误审查/性能基线 | 交付级质量 |

---

## 3. Cycle 1：最小垂直切片

### 3.1 目标

打通 Library → Develop → Batch 完整工作流：选中一张图片、加载默认管线并调节 Exposure、导出为 JPEG。

### 3.2 数据流

```
[Library]
  User 点击文件 → useAppStore.selectFile()
    → 切换 mode 到 develop
    → usePipelineStore.loadGraph(fileId)
      → pipelineApi.getGraph() → Tauri invoke → Rust DAG 引擎
      → 返回 PersistedGraph → Store 解析为 React Flow nodes/edges

[Develop]
  User 拖拽 "Exposure" 算子到 DAG
    → usePipelineStore.addNode(opId)
      → pipelineApi.addNode() → Tauri invoke → Rust DAG 注册节点
      → 返回新 node 数据 → 渲染到 React Flow

  User 滑动 Exposure 滑块
    → SliderWidget.onChange → usePipelineStore.setParams(nodeId, params)
      → pipelineApi.setParams() → Tauri invoke → 参数写入 DAG
      → 触发 preview 更新（debounced 300ms）
        → previewApi.request() → Tauri invoke → Rust 执行管线
        → 通过 event "preview_updated" 推送回前端
        → PreviewView 更新画布

[Batch]
  User 点击 "Send to Batch"
    → useAppStore.sendToBatch() → 切换 mode 到 batch
    → useBatchStore.addJob(fileId, pipelineGraph)
      → batchApi.start() → Tauri invoke → Rust 后台 rayon worker 池
      → 通过 event "batch_progress" 推送进度
      → BatchProgress + StageProgress 实时更新
```

### 3.3 任务清单

| # | 任务 | 涉及文件 | 验证方式 |
|---|------|----------|----------|
| T1 | Library → Develop 模式切换链路 | `useAppStore.ts`, `App.tsx`, `DevelopView.tsx` | 点击图片 → 自动切换到 Develop 页并看到 DAG |
| T2 | 最小 DAG 编辑（添加 Exposure 节点） | `PluginBrowser.tsx`, `PipelineEditor.tsx`, `usePipelineStore.ts` | 点击 Exposure → DAG 中出现该节点 |
| T3 | Exposure 参数调节 + Preview 联动 | `ParameterPanel.tsx`, `SliderWidget.tsx`, `PreviewView.tsx`, `usePipelineStore.ts` | 滑动 Slider → 预览图实时响应 |
| T4 | Send to Batch & 导出 JPEG | `BatchView.tsx`, `BatchQueue.tsx`, `BatchProgress.tsx`, `useBatchStore.ts` | 完整流程从选片到导出 JPEG |
| T5 | 跨 Cycle 基础设施 | 所有组件 | try/catch、三态覆盖、data-testid |

### 3.4 验收标准

```
□ 能在 Library 中看到文件列表
□ 点击图片自动切换到 Develop 视图
□ PluginBrowser 显示可用算子
□ 点击 Exposure 算子添加到 DAG
□ 滑动 Exposure Slider 预览图变化
□ 发送到 Batch 并成功导出 JPEG
□ 所有操作遇到错误显示 toast 提示
□ 无白屏、无控制台错误
```

---

## 4. Cycle 2：Develop 完整化

### 4.1 目标

将 Develop 页面从单算子验证提升到可用的调色工作台覆盖：完整 DAG 编辑 + 全部参数微件 + 多算子 + Preview 增强。

### 4.2 任务清单

| # | 任务 | 详细描述 |
|---|------|----------|
| T1 | 完整 DAG 编辑 | 节点拖拽放置、连线/断线、删除(Delete 键 + 确认)、启用/禁用 toggle、复制/duplicate、画布缩放/平移（React Flow 内置） |
| T2 | 全部参数微件 | CurveWidget（Canvas 渲染）验证、颜色选择器模态框、自动 Schema→Widget 映射完整覆盖率、撤销/重做(Ctrl+Z/Y) |
| T3 | Preview 增强 | 缩放/平移(1:1/Fit)、before/after 对比模式、加载状态(spinner+骨架屏)、缩略图分层回退 |
| T4 | 算子浏览器增强 | 搜索过滤、分类筛选、算子卡片展示（描述/图标） |
| T5 | 更多算子验证 | 白平衡/色调曲线/色阶/对比度饱和度鲜艳度/裁切旋转翻转 — 每个算子验证参数→预览联动 |

### 4.3 验收标准

```
□ 可在 DAG 中自由添加/连接/删除多个算子
□ 全部 6 种 Widget（Slider/Bool/Enum/Number/Text/Curve）正常工作
□ Ctrl+Z/Y 撤销/重做参数变更
□ Preview 支持缩放和 before/after 对比
□ 5+ 内置算子参数调节均能联动预览
□ 搜索算子按名称和分类过滤
```

---

## 5. Cycle 3：Library 完整化

### 5.1 目标

Library 页面从基础文件列表升级为完整的资产管理工具：文件管理 + 分组 + 多选 + Info 面板 + 缩略图系统。

### 5.2 任务清单

| # | 任务 | 详细描述 |
|---|------|----------|
| T1 | 文件管理 | 文件添加（打开对话框 → add）、删除（确认 → remove → Store 更新）、搜索过滤（FilterBar 按文件名/类型/日期）、排序（SortBar 按名称/日期/大小/评级） |
| T2 | 分组管理 | 创建/重命名/删除分组、文件拖入分组、按分组筛选（GroupChips）、分组颜色标签 |
| T3 | 多选交互 | Shift+Click 范围选择、Ctrl+Click 切换选择、多选后批量操作（评级/标签/Send-to-Batch） |
| T4 | Info 面板 | EXIF 数据显示（ExifView）、直方图预览（HistogramView）、评级编辑（RatingEditor）、分组信息 |
| T5 | 缩略图系统 | 懒加载虚拟滚动（大量文件不卡顿）、缩略图缓存状态显示、生成失败优雅降级 |

### 5.3 验收标准

```
□ 能从文件对话框导入图片
□ 按名称/日期/评级排序正确
□ 创建/重命名/删除分组工作正常
□ Shift+Click 和 Ctrl+Click 多选正确
□ Info 面板显示 EXIF 数据
□ 缩略图懒加载滚动流畅（100+ 文件）
```

---

## 6. Cycle 4：Batch 完整化

### 6.1 目标

Batch 页面支持完整的批量导出工作流：队列管理 + 实时进度 + 日志 + 参数覆写。

### 6.2 任务清单

| # | 任务 | 详细描述 |
|---|------|----------|
| T1 | 批处理队列 | 任务入队/出队、队列持久化、拖拽调整顺序 |
| T2 | 进度实时监控 | BatchProgress 整体进度条(已完成/总计)、StageProgress 逐阶段显示(解码→处理→编码→写入)、每任务时长和状态、暂停/继续/取消 |
| T3 | 日志系统 | BatchLog 滚动日志视图、错误/警告/信息分级、日志导出 |
| T4 | 参数覆写 | 批量任务覆写输出参数(格式/质量/尺寸)、输出目录选择 |

### 6.3 验收标准

```
□ 多个任务入队并显示在队列中
□ 点击"开始"后进度条实时更新
□ 可暂停/恢复/取消批处理
□ 日志分级显示（错误/警告/信息）
□ 可覆写输出格式和输出目录
□ 取消后清理部分生成的文件
```

---

## 7. Cycle 5：构建 + CI + 安装包

### 7.1 目标

从开发环境推向可分发安装包，CI 流水线全自动化。

### 7.2 任务清单

| # | 任务 | 详细描述 |
|---|------|----------|
| T1 | 构建脚本 | 审查 Makefile.toml、确保 `cargo tauri build` 一行命令搞定、`tauri dev` 一键启动 |
| T2 | CI 流水线 | lint(ESLint + clippy)、typecheck(`tsc --noEmit`)、单元测试(Vitest + Cargo test)、E2E(Playwright)、构建产物 |
| T3 | 安装包生成 | Tauri bundle 配置审查（图标/名称/分类/描述）、Linux AppImage/deb、Windows MSI/NSIS |
| T4 | 全流程 E2E 回归 | Playwright 覆盖从启动到退出的完整工作流、跨页面状态一致性验证 |

### 7.3 验收标准

```
□ CI 流水线全绿（lint → typecheck → test → build → E2E）
□ Linux AppImage 可安装并正常启动
□ Windows MSI 可安装并正常启动
□ E2E 测试覆盖完整工作流
```

---

## 8. Cycle 6：文档 + 打磨

### 8.1 目标

用户文档 + 架构文档 + 错误处理全面审查 + 性能基线。

### 8.2 任务清单

| # | 任务 | 详细描述 |
|---|------|----------|
| T1 | 用户文档 | VitePress 站点填充：快速入门、用户指南（Library/Develop/Batch 三大模式）、算子参考、常见问题 |
| T2 | 架构文档 | Rust crate 职责说明、前端组件树与数据流图、插件开发指南更新 |
| T3 | 错误处理审查 | 每个 Tauri 命令返回有意义的错误信息、前端 API 调用有用户可读的错误提示、全局 ErrorBoundary 兜底、启动失败诊断输出 |
| T4 | 性能基线 | Rust 后端 `cargo bench` 基线、前端 bundle size 审计(`vite build --report`)、缩略图生成性能、大图(100MP+) 管线执行性能 |

### 8.3 验收标准

```
□ 用户文档覆盖快速入门 + 三大模式操作指南
□ 插件作者文档完整准确
□ 每个 API 错误都有用户可读的提示
□ 性能基线文档化（benchmark 结果）
□ 首屏加载 < 2s（开发机基准）
```

---

## 9. 跨 Cycle 质量红线

以下红线是每个 Cycle 的**硬性要求**，不达标不能推进到下一 Cycle：

```
□ 所有新组件覆盖 Empty / Loading / Error 三态
□ 所有 API 调用包装 try/catch + 用户可见错误提示（toast）
□ 无 console.error 日志（预期的业务错误除外）
□ TypeScript strict 模式无新增报错
□ Rust clippy 无新增 warning
□ 新增功能有对应测试（单元 or 集成 or E2E）
□ 前后端类型对齐（无 serde 反序列化不匹配）
□ E2E 测试为该 Cycle 的关键路径编写
```

---

## 10. 实现形式

### 10.1 开发模式

每个 Cycle 在独立的 git worktree 中实现，创建独立分支 `feat/cycle-*`，完成后通过 PR 合入 main：

```
main (稳定基线) ────┬──── feat/cycle-1 ── PR ──→ main
                    ├──── feat/cycle-2 ── PR ──→ main
                    ├──── feat/cycle-3 ── PR ──→ main
                    ├──── feat/cycle-4 ── PR ──→ main
                    ├──── feat/cycle-5 ── PR ──→ main
                    └──── feat/cycle-6 ── PR ──→ main
```

**原因**：Phase 4 修复在 main 上持续进行，worktree 隔离避免冲突，且支持多 Task 并行开发。

### 10.2 任务粒度与执行方式

| 粒度 | 预估 | 示例 | 执行工具 |
|------|------|------|----------|
| Cycle | ~5 天 | Cycle 1：最小垂直切片 | `superpowers:writing-plans` 生成实施计划 |
| Task | ~1 天 | T3：Exposure 参数调节 + Preview 联动 | `superpowers:subagent-driven-development` |
| Step | ~1-2 小时 | T3-S2：实现 setParams → previewApi.request 链路 | 单 agent 会话 |

每个 Task 的执行流程：

```
writing-plans 输出 Step 级分解
  → subagent-driven-dev agent 实现代码 + 测试
  → verification-before-completion 检查质量红线
  → 下一 Task（可并行）
```

### 10.3 验证手段：三层验证体系

#### Level 1：单元/集成验证 — 不启动 GUI

**工具**：Vitest（前端）+ Cargo test（后端）
**耗时**：秒级
**触发**：每次 Task 完成后自动运行

| 覆盖对象 | 手段 | 示例 |
|----------|------|------|
| Zustand Store actions | `vitest` 直接调用 store action | `usePipelineStore.addNode()` → state.nodes.length +1 |
| API 适配层 | `vitest` mock invoke | `pipelineApi.getGraph()` 调用正确 cmd 名 |
| Tauri 命令函数 | `cargo test` | `pipeline_add_node` 返回正确结构 |
| React 组件渲染 | `vitest` + testing-library | `SliderWidget` 渲染滑块并响应 onChange |

**示例测试代码**：

```typescript
// Vitest store test — 不启动 GUI
it('addNode adds node to pipeline state', async () => {
  const prev = usePipelineStore.getState().nodes.length;
  await usePipelineStore.getState().addNode('exposure');
  expect(usePipelineStore.getState().nodes.length).toBe(prev + 1);
});
```

#### Level 2：Tauri 集成验证 — 启动完整桌面应用

**工具**：Playwright + tauri-driver（WebDriver 协议）
**耗时**：分钟级
**触发**：Cycle 验收阶段运行

核心手段：**模拟鼠标点击 + 键盘输入，操作真实 Tauri 窗口中的 WebView UI**。

```
Playwright test script
  ↓
tauri-driver (WebDriver 协议桥)
  ↓
Tauri 应用窗口（真实启动）
  ├── Rust 后端（真实进程）
  ├── WebView（渲染 React UI）
  └── 事件系统（invoke + event）
```

**示例 E2E 测试**（Cycle 1 核心路径）：

```typescript
test('完整工作流：选片 → 调 exposure → 导出 JPEG', async () => {
  // 依赖：前端组件均标注 data-testid 属性

  // Library：点击第一张图片
  await window.click('[data-testid="image-card-0"]');
  await expect(window.getByTestId('develop-view')).toBeVisible();

  // PluginBrowser：点击 Exposure 算子
  await window.click('[data-testid="plugin-exposure"]');
  await expect(window.getByTestId('dag-node-exposure')).toBeVisible();

  // 滑动 Exposure 滑块到 +1.5
  await window.fill('[data-testid="param-exposure"]', '1.5');

  // 等待预览更新
  await window.waitForSelector('[data-testid="preview-loading"]', {
    state: 'hidden', timeout: 5000,
  });

  // 发送到 Batch
  await window.click('[data-testid="send-to-batch"]');
  await expect(window.getByTestId('batch-view')).toBeVisible();
  await expect(window.getByTestId('batch-job-0')).toBeVisible();

  // 开始批处理
  await window.click('[data-testid="batch-start"]');
  await expect(window.getByTestId('batch-completed')).toBeVisible({ timeout: 30000 });

  // 验证导出文件存在
  const fs = await import('fs');
  expect(fs.existsSync('/tmp/imgcore-export/test.jpeg')).toBe(true);
});
```

**前端基础设施要求**：所有关键交互元素标注 `data-testid` 属性，E2E 测试通过 data-testid 定位而非 CSS 选择器。

#### Level 3：手动验收 — 人眼看

**工具**：本机 `tauri dev`
**耗时**：随 Cycle 增长（15-30 分钟）
**触发**：Cycle 末尾，开发者执行

| 检查项 | 具体内容 |
|--------|----------|
| 视觉效果 | 主题一致性、布局不扭曲、过渡动画流畅 |
| 交互手感 | 拖拽顺滑、点击反馈即时、滚动跟手 |
| 边界感受 | 空列表提示友好、错误 toast 不烦人 |
| 真实图片 | 用 50MP RAW 文件实测性能 |

### 10.4 测试策略分层总结

| 层级 | 工具 | 耗时 | 触发时机 | 执行者 |
|------|------|------|----------|--------|
| 单元测试 | Vitest / Cargo test | 秒级 | Task 完成自动 | SDD agent |
| 集成测试 | Vitest / Cargo test | 秒级 | Cycle 验证 | 验证 agent |
| E2E 测试 | Playwright + tauri-driver | 分钟级 | Cycle 验收 | 验证 agent |
| 类型检查 | `tsc --noEmit` | 秒级 | 每次提交 CI | CI |
| Lint | ESLint / clippy | 秒级 | 每次提交 CI | CI |
| 构建 | `cargo build` / `vite build` | 分钟级 | 每次提交 CI | CI |
| 手动验收 | 开发者运行 `tauri dev` | 15-30 分 | Cycle 末 | 开发者 |

### 10.5 Cycle 1 验证矩阵（具体到测试形式）

| Task | 测试类型 | 具体手段 | 执行时机 |
|------|----------|----------|----------|
| T1 模式切换 | Vitest 单元 | `useAppStore.selectFile()` → `mode === 'develop'` | Task 完成 |
| T1 模式切换 | Playwright E2E | 点击 Library 图片 → DevelopView 可见 | Cycle 验收 |
| T2 添加节点 | Vitest 单元 | `usePipelineStore.addNode()` → nodes 更新 | Task 完成 |
| T2 添加节点 | Playwright E2E | 点击 PluginCard → DagNode 在画布上 | Cycle 验收 |
| T3 参数调节 | Vitest 组件 | SliderWidget onChange → 调用回调 | Task 完成 |
| T3 Preview 联动 | Playwright E2E | 滑动 slider → 等待 preview_updated event | Cycle 验收 |
| T4 批量导出 | Cargo test | `batch_start` 命令返回正确状态 | Task 完成 |
| T4 批量导出 | Playwright E2E | Send to Batch → Start → 完成 → 文件存在 | Cycle 验收 |
| T5 错误处理 | Vitest 单元 | API mock 失败 → toast 显示 | Task 完成 |
| T5 三态覆盖 | Vitest 组件 | 组件在 loading/empty/error 下渲染 | Task 完成 |

---

## 11. 验收标准

### 10.1 E2E 测试场景矩阵

| Cycle | E2E 场景 | Playwright 覆盖 |
|-------|----------|----------------|
| 1 | 选图 → 调 exposure → 导出 JPEG | 核心链路 |
| 2 | 创建 3+ 节点完整管线、撤销/重做、before/after 对比 | 扩展链路 |
| 3 | 导入 100 张图、筛选、分组、批量操作 | 资产管理 |
| 4 | 提交批处理、监控进度、查看日志、取消任务 | 批处理链路 |
| 5 | 安装后启动 → 完整工作流 → 退出 | 全流程回归 |

### 10.2 最终交付标准

```
□ Library/Develop/Batch 三模式完整可操作
□ 核心工作流（选片 → 调色 → 导出）无阻塞
□ 错误时 UI 友好提示，不崩溃不白屏
□ 跨平台构建（Linux AppImage + Windows MSI）
□ CI 流水线全自动化
□ 用户文档完整
□ 性能基线建立（benchmark + bundle size）
```

---

## 11. 工作量估算

| Cycle | 预估人天 | 主要风险 |
|-------|----------|----------|
| 1 — 最小垂直切片 | 5 天 | Preview 事件链路未完全验证 |
| 2 — Develop 完整化 | 5 天 | CurveWidget Canvas 交互复杂度 |
| 3 — Library 完整化 | 5 天 | 大量文件虚拟滚动性能 |
| 4 — Batch 完整化 | 5 天 | 批处理取消/暂停状态机正确性 |
| 5 — 构建 + CI | 3 天 | 跨平台构建环境差异 |
| 6 — 文档 + 打磨 | 3 天 | 文档覆盖完整性 |
| **总计** | **~26 天** | |

---

## 附录：术语对照

| 术语 | 说明 |
|------|------|
| DAG | Directed Acyclic Graph，有向无环图，用于表示图片处理管线 |
| Widget | 参数微件，根据 JSON Schema 自动生成的 UI 控件 |
| Cycle | 迭代周期，包含完整的实现 → 测试 → 文档 → 验收流程 |
| Tauri | Rust 桌面应用框架，将 Web 前端打包为原生桌面应用 |
| Zustand | 轻量级 React 状态管理库 |
| Fluent 2 | Microsoft 设计系统，提供 React 组件库 |

---

## 附录：与已有文档的关系

| 已有文档 | 与本设计的关系 |
|----------|---------------|
| `2026-07-26-gui-v2-integration-design.md` | 架构基础，本设计直接引用其组件树和 Store 定义 |
| `2026-07-26-photopipeline-layout-design.md` | 布局方案，Cycle 1-4 直接实现 |
| `2026-07-26-backend-api-v2-design.md` | API 定义，Cycle 1-4 验证 API 一致性 |
| `2026-07-27-backend-v2-merge-design.md` | 后端合并验证，假设已完成 |
| `2026-07-28-systematic-fix-phase{1-4}-design.md` | 修复成果，Cycle 1 直接继承其测试和修复 |
