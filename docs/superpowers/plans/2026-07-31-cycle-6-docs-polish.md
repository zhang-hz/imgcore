# Cycle 6: 文档 + 打磨 — MSDN 级文档体系

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development. Steps use checkbox (`- [ ]`) syntax. **每 Task 必须经过完整 review cycle（spec compliance + code quality）才能进入下一 Task。**
>
> **质量要求：** 所有实现和修复必须通过 subagent 执行，禁止内联修复。Critical/Important 问题必须修复后才能进入下一 Task。
>
> **文档质量目标（MSDN / Apple Developer 级别）：**
> 1. 每个 API 文档必须包含：函数签名、参数表（名称/类型/必填/描述）、返回值、错误码、示例代码
> 2. 每个概念指南必须包含：概述、架构图（ASCII）、数据流、代码示例、相关主题链接
> 3. 每个用户指南必须包含：前提条件、分步操作、截图占位、常见问题
> 4. 术语一致性：全站使用统一术语表（文档内引用）
> 5. 版本标注：每页头部标注"最后更新日期"和"适用版本"

**Goal:** 建立 MSDN 级文档体系（用户指南 + API 参考 + 架构文档 + 插件开发指南），修复错误处理 UX 缺陷，建立性能基线。

**Architecture:** 五条线：(1) 文档基础设施 — 模板/术语表/导航；(2) 用户文档 — 快速入门 + 三大模式指南；(3) API 参考 — 57 命令完整文档；(4) 开发者文档 — 架构/插件/错误处理； (5) 性能基线。每部分文档按统一模板撰写，经 review 验证。

**Tech Stack:** VitePress 1.3, Tauri v2, Rust, TypeScript, Vite 5, Vitest

## Global Constraints

- 文档变更必须可构建：`cd docs && npx vitepress build` 通过
- 所有代码变更必须通过：vitest + tsc（0 新增错误）
- 错误处理修复必须覆盖成功 + 失败路径测试
- 性能修复必须记录修复前后数据
- 每个新增文档页必须加入 sidebar 配置
- 每个文档页必须包含：`> 最后更新：YYYY-MM-DD` 头部 + 术语表引用
- API 文档必须覆盖全部 57 个 Tauri 命令

---

## 文件结构

| # | 文件 | 操作 |
|---|------|------|
| 1 | `docs/.vitepress/config.ts` | 修改 — 导航结构重构 |
| 2 | `docs/guide/glossary.md` | 创建 — 术语表 |
| 3 | `docs/guide/quickstart.md` | 修改 — 快速入门 |
| 4 | `docs/guide/library.md` | 修改 — Library 模式指南 |
| 5 | `docs/guide/develop.md` | 修改 — Develop 模式指南 |
| 6 | `docs/guide/batch.md` | 修改 — Batch 模式指南 |
| 7 | `docs/guide/faq.md` | 修改 — 常见问题 |
| 8 | `docs/api/commands.md` | 创建 — 57 命令完整参考 |
| 9 | `docs/api/events.md` | 修改 — 事件参考 |
| 10 | `docs/api/errors.md` | 创建 — 错误码参考 |
| 11 | `docs/architecture/overview.md` | 修改 — 架构总览 |
| 12 | `docs/architecture/data-flow.md` | 修改 — 数据流 |
| 13 | `docs/plugin/develop-guide.md` | 创建 — 插件开发指南 |
| 14 | `docs/dev/benchmarks.md` | 创建 — 性能基线 |
| 15 | `frontend/src/api/client.ts` | 修改 — 解析 ApiError |
| 16 | `frontend/src/components/shared/Toast.tsx` | 修改 — 显示后端 message |
| 17 | `frontend/src/App.tsx` | 修改 — 启动失败 toast + React.lazy |
| 18 | `crates/imgcore-tui/src/commands/batch.rs` | 修改 — 空消息修复 |
| 19 | `crates/imgcore-tui/src/commands/preview.rs` | 修改 — unwrap 替换 |
| 20 | `frontend/src/__tests__/api.test.ts` | 修改 — ApiError 解析测试 |
| 21 | `frontend/src/__tests__/App.test.tsx` | 修改 — 启动失败测试 |
| 22 | `benches/io_bench.rs` | 修改 — fixture 缺失时失败 |
| 23 | `benches/dag_bench.rs` | 修改 — 真实 DAG 评估 |

---

### T1: 文档基础设施 — 模板 + 术语表 + 导航

**Files:** 1, 2

**Goal:** 建立 MSDN 级文档的统一结构。

#### T1-A: 术语表

- [ ] **Step 1: 创建 docs/guide/glossary.md**

```markdown
# 术语表

> 最后更新：2026-07-31
> 适用版本：0.1.0

本文档定义 imgcore 全站文档使用的标准术语。所有文档页必须引用本表。

## A

### AlignedVec
内存对齐的像素存储容器。见 [buffer 架构](../architecture/buffer.md)。

## B

### Batch（批处理）
将一组文件应用同一管线并导出的过程。见 [Batch 模式指南](batch.md)。

### BatchFullStatus
批处理完整状态快照，包含 state/items/total/done/success/failed/stages。

## C

### CSP（Content Security Policy）
浏览器内容安全策略，限制可加载资源来源。

## D

### DAG（Directed Acyclic Graph）
有向无环图，imgcore 管线编辑的核心数据结构。

### Develop（调色模式）
三大模式之一，用于管线编辑和参数调节。

## E

### Event（事件）
Tauri 后端 → 前端的状态推送机制。

### EXIF
Exchangeable Image File Format，图片元数据标准。

## F

### FileEntry
文件库中的文件条目。

## G

### Group（分组）
文件的逻辑集合，用于筛选和批量操作。

## H

### Histogram（直方图）
像素亮度分布统计。

## I

### ImageF32
32 位浮点图像数据格式。

## L

### Library（图库模式）
三大模式之一，用于文件管理和浏览。

## O

### Operator（算子）
图像处理操作单元，可组合为管线。

## P

### Pipeline（管线）
由多个算子组成的处理流程。

### Preset（预设）
保存的管线配置。

### Preview（预览）
实时图像预览机制。

## S

### Schema（参数模式）
算子参数的 JSON Schema 描述。

### Store（状态仓库）
Zustand 前端状态管理。

## T

### Tauri
Rust 桌面应用框架，imgcore 的运行时外壳。

### Thumbnail（缩略图）
小尺寸图像预览。

## W

### Widget（微件）
参数编辑 UI 控件。
```

- [ ] **Step 2: 在 config.ts 中追加到 guide 导航**

- [ ] **Step 3: 提交**

```bash
git add docs/guide/glossary.md docs/.vitepress/config.ts
git commit -m "docs(cycle6): add glossary and nav entry"
```

#### T1-B: 导航结构重构

- [ ] **Step 1: 阅读当前 config.ts**

```bash
cat docs/.vitepress/config.ts
```

- [ ] **Step 2: 重构 sidebar**

按以下结构组织：

```typescript
sidebar: {
  '/guide/': [
    { text: '快速入门', link: '/guide/quickstart' },
    { text: 'Library 模式', link: '/guide/library' },
    { text: 'Develop 模式', link: '/guide/develop' },
    { text: 'Batch 模式', link: '/guide/batch' },
    { text: '常见问题', link: '/guide/faq' },
    { text: '术语表', link: '/guide/glossary' },
  ],
  '/api/': [
    { text: '命令参考', link: '/api/commands' },
    { text: '事件参考', link: '/api/events' },
    { text: '错误码参考', link: '/api/errors' },
  ],
  // ... 其他区块保持
}
```

- [ ] **Step 3: 验证构建**

```bash
cd docs && npx vitepress build 2>&1 | tail -3
```
Expected: 通过

- [ ] **Step 4: 提交**

```bash
git add docs/.vitepress/config.ts
git commit -m "docs(cycle6): restructure navigation"
```

#### T1 验收清单

```
☑ glossary.md 存在并覆盖全站术语
☑ sidebar 结构清晰
☑ vitepress build 通过
```

---

### T2: 用户文档 — MSDN 级快速入门 + 三大模式指南

**Files:** 3, 4, 5, 6, 7

**Goal:** 每个用户文档按统一模板撰写：前提条件 / 分步操作 / 截图占位 / 常见问题 / 相关主题。

#### T2-A: 快速入门重写

- [ ] **Step 1: 阅读当前 quickstart.md**

- [ ] **Step 2: 重写为 MSDN 级结构**

```markdown
# 快速入门

> 最后更新：2026-07-31
> 适用版本：0.1.0
> 相关主题：[术语表](glossary.md) · [Library 模式](library.md) · [Develop 模式](develop.md)

## 概述

imgcore 是一款面向专业摄影师的开源图像处理平台，对标 Darktable / RAW Therapee。本指南帮助您在 5 分钟内完成第一次图像处理。

## 前提条件

| 项目 | 要求 |
|------|------|
| 操作系统 | Linux (Ubuntu 22.04+) 或 Windows 10+ |
| Rust | stable 工具链 |
| Node.js | 18+ |

## 安装

### 1. 克隆仓库

\`\`\`bash
git clone https://github.com/your-org/PhotoPipeline.git
cd PhotoPipeline
\`\`\`

### 2. 安装依赖

\`\`\`bash
# Linux (Ubuntu/Debian)
sudo apt-get install -y libwebkit2gtk-4.1-dev libxdo-dev libappindicator3-dev librsvg2-dev libxkbcommon-dev
# Rust 工具链
rustup component add clippy rustfmt
# Node 依赖
cd frontend && npm install && cd ..
\`\`\`

### 3. 启动开发环境

\`\`\`bash
cargo make dev
\`\`\`

启动后会自动打开应用窗口。

## 第一次图像处理（5 分钟）

### 1. 导入图片

1. 点击 **Import** 按钮
2. 选择一张图片（支持 RAW / JPEG / PNG / TIFF）
3. 图片出现在左侧胶片带中

### 2. 进入调色模式

1. 点击图片缩略图 — 自动切换到 **Develop** 模式
2. 从左侧 **插件列表** 拖拽 **Exposure** 到管线编辑器

### 3. 调节参数

1. 点击管线中的 **Exposure** 节点
2. 在右侧参数面板拖动 **Exposure** 滑块
3. 预览窗口实时更新

### 4. 批量导出

1. 返回 **Library** 模式
2. 选择多张图片（Ctrl+Click）
3. 点击 **Send to Batch**
4. 在 **Batch** 模式点击 **Start**

## 常见问题

| 问题 | 解决方案 |
|------|----------|
| 无法连接后端 | 检查 \`cargo make dev\` 是否正在运行 |
| 无法导入 RAW | 确认 libraw 已安装 |
| 预览无响应 | 点击重试按钮或重启应用 |

## 下一步

- [Library 模式指南](library.md) — 文件管理
- [Develop 模式指南](develop.md) — 管线编辑
- [Batch 模式指南](batch.md) — 批量处理
```

- [ ] **Step 3: 提交**

```bash
git add docs/guide/quickstart.md
git commit -m "docs(cycle6): rewrite quickstart to MSDN quality"
```

#### T2-B: Library 模式指南

- [ ] **Step 1: 重写 library.md**

按模板结构（概述/前提条件/界面布局/功能详解/键盘快捷键/常见问题/相关主题）撰写。必须包含：

```markdown
# Library 模式指南

> 最后更新：2026-07-31
> 相关主题：[术语表](glossary.md) · [快速入门](quickstart.md)

## 概述
Library 模式用于管理图片文件...

## 界面布局
三栏布局：
- 左栏：胶片带（搜索/排序/分组/文件列表）
- 中栏：画廊网格
- 右栏：信息面板（EXIF/直方图/评级）

## 功能详解

### 导入文件
1. 点击工具栏 **Import** 按钮
2. 在文件对话框中选择图片（支持多选）
3. 图片自动加入文件库

### 搜索与过滤
- 名称搜索：在搜索框输入文件名关键词
- 类型过滤：下拉选择 All/Image/RAW
- 分组过滤：点击分组芯片

### 排序
- 工具栏排序按钮：切换名称/日期
- 支持升序/降序

### 多选操作
| 操作 | 方式 |
|------|------|
| 单选 | 单击 |
| 多选 | Ctrl+Click |
| 范围选择 | Shift+Click |
| 全选 | Ctrl+A |
| 取消选择 | Esc |

### 批量操作
- 批量评级：多选后使用右键菜单
- 发送到批处理：点击 Send to Batch

### 分组管理
- 创建：点击 + 按钮输入名称
- 重命名/删除：右键分组芯片
- 文件加入分组：右键图片 → Add to Group

## 键盘快捷键

| 快捷键 | 功能 |
|--------|------|
| Ctrl+1 | 切换到 Library |
| Ctrl+2 | 切换到 Develop |
| Ctrl+3 | 切换到 Batch |
| Ctrl+A | 全选 |
| Esc | 取消选择 |
| Delete | 删除选中文件 |

## 常见问题

| 问题 | 解决方案 |
|------|----------|
| 导入失败 | 确认文件格式受支持 |
| 缩略图不显示 | 等待后台生成或点击重试 |

## 相关主题
- [快速入门](quickstart.md)
- [术语表](glossary.md)
```

- [ ] **Step 2: 提交**

```bash
git add docs/guide/library.md
git commit -m "docs(cycle6): rewrite library guide to MSDN quality"
```

#### T2-C: Develop 模式指南

- [ ] **Step 1: 重写 develop.md**

按同样模板撰写，覆盖：管线编辑（添加节点/连线/参数调节/启用禁用/复制/删除）、参数面板（滑块/曲线/颜色）、预览（缩放/对比）、键盘快捷键。

- [ ] **Step 2: 提交**

```bash
git add docs/guide/develop.md
git commit -m "docs(cycle6): rewrite develop guide to MSDN quality"
```

#### T2-D: Batch 模式指南

- [ ] **Step 1: 重写 batch.md**

覆盖：队列管理、开始/暂停/恢复/取消、进度监控（整体+阶段）、日志分级、参数设置（并发/重试/输出格式）。

- [ ] **Step 2: 提交**

```bash
git add docs/guide/batch.md
git commit -m "docs(cycle6): rewrite batch guide to MSDN quality"
```

#### T2-E: FAQ 重写

- [ ] **Step 1: 重写 faq.md**

按分类组织：安装问题 / 使用问题 / 性能问题 / 错误解决。

- [ ] **Step 2: 提交**

```bash
git add docs/guide/faq.md
git commit -m "docs(cycle6): rewrite FAQ"
```

#### T2 验收清单

```
☑ 每个指南包含：概述/前提条件/界面布局/功能详解/键盘快捷键/常见问题/相关主题
☑ 每个页面头部含"最后更新"和"适用版本"
☑ 术语引用链接到 glossary.md
☑ vitepress build 通过
```

---

### T3: API 参考 — 57 命令完整文档

**Files:** 8, 9, 10

**Goal:** 每个 Tauri 命令文档包含：签名/参数表/返回值/错误码/示例。

#### T3-A: 创建 docs/api/commands.md

- [ ] **Step 1: 阅读现有 API 参考和所有命令源**

```bash
ls crates/imgcore-tui/src/commands/*.rs
# 每个文件读签名
grep -n "pub fn" crates/imgcore-tui/src/commands/*.rs
```

- [ ] **Step 2: 撰写 57 命令完整参考**

按模块组织（files/operators/pipeline/groups/presets/batch/preview/settings/system），每个命令格式：

```markdown
### files_list

列出文件库中的所有文件。

**签名**

\`\`\`typescript
filesApi.list(): Promise<FileEntry[]>
\`\`\`

**参数**

| 名称 | 类型 | 必填 | 描述 |
|------|------|------|------|
| — | — | — | 无参数 |

**返回值**

| 类型 | 描述 |
|------|------|
| `FileEntry[]` | 文件条目数组 |

**错误码**

| 代码 | 描述 |
|------|------|
| `state_error` | 状态加载失败 |

**示例**

\`\`\`typescript
import { filesApi } from './api/files';
const files = await filesApi.list();
console.log(files.length, 'files');
\`\`\`
```

必须覆盖全部 57 个命令。

- [ ] **Step 3: 提交**

```bash
git add docs/api/commands.md
git commit -m "docs(cycle6): add complete 57-command API reference"
```

#### T3-B: 创建 docs/api/errors.md

- [ ] **Step 1: 阅读 error.rs**

```bash
cat crates/imgcore-tui/src/error.rs
```

- [ ] **Step 2: 撰写错误码参考**

```markdown
# 错误码参考

> 最后更新：2026-07-31
> 适用版本：0.1.0

## 错误结构

所有 Tauri 命令错误通过统一结构返回：

\`\`\`json
{
  "code": "invalid_params",
  "message": "preset_id must be a valid UUID",
  "details": {}
}
\`\`\`

## 错误码表

| 代码 | 描述 | 触发场景 | 处理建议 |
|------|------|----------|----------|
| `invalid_params` | 参数无效 | 参数类型/格式错误 | 检查传入参数 |
| `not_found` | 资源不存在 | 文件/分组/预设不存在 | 刷新列表 |
| `save_error` | 保存失败 | 持久化失败 | 检查磁盘空间 |
| `decode_error` | 解码失败 | 图片无法解码 | 确认文件格式 |
| `batch_not_found` | 批处理不存在 | batch_id 无效 | 重新启动批处理 |
| `preset_not_found` | 预设不存在 | preset_id 无效 | 检查预设 ID |
| `internal_error` | 内部错误 | 未预期异常 | 查看日志 |
```

- [ ] **Step 3: 提交**

```bash
git add docs/api/errors.md
git commit -m "docs(cycle6): add error code reference"
```

#### T3 验收清单

```
☑ commands.md 覆盖全部 57 个命令
☑ 每个命令含签名/参数表/返回值/错误码/示例
☑ errors.md 列出所有实际使用的错误码
☑ vitepress build 通过
```

---

### T4: 错误处理 UX 修复

**Files:** 15, 16, 17, 18, 19, 20, 21

**Goal:** 前端显示后端结构化错误信息，启动失败可见，后端空消息/panic 修复。

#### T4-A: 前端解析 ApiError

- [ ] **Step 1: 写失败测试**

```typescript
// frontend/src/__tests__/api.test.ts — 追加
it('parses ApiError JSON from Tauri invoke rejection', async () => {
  // 模拟 invoke 拒绝，错误字符串包含 JSON
  vi.mock('@tauri-apps/api/core', () => ({
    invoke: vi.fn().mockRejectedValue(
      new Error('Error invoking RPC: files_list: {"code":"state_error","message":"failed to load state","details":{}}')
    ),
  }));
  const listener = vi.fn();
  window.addEventListener('imgcore:api-error', listener);

  await expect(api.invoke('files_list')).rejects.toThrow();
  const detail = listener.mock.calls[0][0].detail;
  expect(detail.code).toBe('state_error');
  expect(detail.message).toBe('failed to load state');
});

it('falls back to raw message when error is not JSON', async () => {
  vi.mock('@tauri-apps/api/core', () => ({
    invoke: vi.fn().mockRejectedValue(new Error('Network error')),
  }));
  const listener = vi.fn();
  window.addEventListener('imgcore:api-error', listener);

  await expect(api.invoke('files_list')).rejects.toThrow();
  const detail = listener.mock.calls[0][0].detail;
  expect(detail.code).toBe('unknown_error');
  expect(detail.message).toContain('Network error');
});
```

- [ ] **Step 2: 运行测试 — 确认失败**

```bash
cd /home/gmw/Code/PhotoPipeline/frontend && npx vitest run api.test.ts 2>&1 | tail -5
```
Expected: 失败（当前不解析 JSON）

- [ ] **Step 3: 修改 client.ts**

```typescript
// frontend/src/api/client.ts — invoke catch 部分
catch (err) {
  console.error(`[API] ${cmd} failed:`, err);
  let code = 'unknown_error';
  let message = String(err);
  try {
    const raw = String(err);
    const jsonStart = raw.indexOf('{');
    if (jsonStart >= 0) {
      const parsed = JSON.parse(raw.slice(jsonStart));
      if (parsed.code) code = parsed.code;
      if (parsed.message) message = parsed.message;
    }
  } catch {
    // 非 JSON 错误，保留原始消息
  }
  window.dispatchEvent(
    new CustomEvent('imgcore:api-error', {
      detail: { cmd, code, message, error: String(err) },
    })
  );
  throw err;
}
```

- [ ] **Step 4: 运行测试 — 确认通过**

```bash
npx vitest run api.test.ts 2>&1 | tail -5
```
Expected: 通过（含 2 个新测试）

- [ ] **Step 5: 修改 Toast.tsx**

找到 `imgcore:api-error` 监听处，使用 detail.message：

```typescript
// Toast.tsx — 监听器内
const detail = (e as CustomEvent).detail;
const title = `Command failed: ${detail.cmd}`;
const message = detail.message && detail.message !== `Command failed: ${detail.cmd}`
  ? detail.message
  : `Command ${detail.cmd} failed (${detail.code})`;
// 显示 message
```

- [ ] **Step 6: 提交**

```bash
git add frontend/src/api/client.ts frontend/src/components/shared/Toast.tsx frontend/src/__tests__/api.test.ts
git commit -m "feat(cycle6): parse ApiError JSON in frontend, show backend messages"
```

#### T4-B: 启动失败 toast

- [ ] **Step 1: 修改 App.tsx init**

在 init useEffect 的 catch 中追加 toast：

```typescript
catch (e) {
  console.warn('Init warning (Tauri backend may not be available):', e);
  useToastStore.getState().showToast({
    type: 'warning',
    title: 'Backend unavailable',
    message: '无法连接后端，请确认服务已启动',
  });
}
```

- [ ] **Step 2: 写测试**

```typescript
// App.test.tsx — 追加
it('shows toast when backend init fails', async () => {
  // mock filesApi.list 拒绝
  // render App
  // 等待 toast 出现
});
```

- [ ] **Step 3: 运行测试**

```bash
npx vitest run App.test.tsx 2>&1 | tail -5
```
Expected: 通过

- [ ] **Step 4: 提交**

```bash
git add frontend/src/App.tsx frontend/src/__tests__/App.test.tsx
git commit -m "feat(cycle6): show toast on backend startup failure"
```

#### T4-C: 后端错误修复

- [ ] **Step 1: 修复 batch.rs 空消息**

```rust
// batch.rs — 约 50 行
api_err!("preset_not_found", "preset not found")
```

- [ ] **Step 2: 修复 preview.rs unwrap**

将 `render_states().lock().unwrap()` 替换为：

```rust
let states = render_states().lock().map_err(|e| api_err!("internal_error", format!("render state lock poisoned: {e}")))?;
```

- [ ] **Step 3: 运行 Rust 测试**

```bash
cargo test -p imgcore-tui --features tauri-backend 2>&1 | tail -5
```
Expected: 通过

- [ ] **Step 4: 提交**

```bash
git add crates/imgcore-tui/src/commands/batch.rs crates/imgcore-tui/src/commands/preview.rs
git commit -m "fix(cycle6): fix empty error message, replace unwrap in preview.rs"
```

#### T4 验收清单

```
☑ client.ts 解析 ApiError {code, message}
☑ Toast 显示后端 message
☑ 启动失败显示 toast
☑ batch.rs 空消息修复
☑ preview.rs 无 unwrap
☑ api.test.ts 覆盖 ApiError 解析（2 个新测试）
☑ App.test.tsx 覆盖启动失败 toast
```

---

### T5: 性能 — 代码分割 + bench 硬化 + 基线文档

**Files:** 17, 22, 23, 14, 1

**Goal:** 主 bundle 减小，bench 真实可用，基线文档化。

#### T5-A: React.lazy 代码分割

- [ ] **Step 1: 修改 App.tsx**

```typescript
import { lazy, Suspense, useEffect } from 'react';

const LibraryView = lazy(() => import('./routes/LibraryView').then(m => ({ default: m.LibraryView })));
const DevelopView = lazy(() => import('./routes/DevelopView').then(m => ({ default: m.DevelopView })));
const BatchView = lazy(() => import('./routes/BatchView').then(m => ({ default: m.BatchView })));
```

渲染部分包 Suspense：

```typescript
<Suspense fallback={<div style={{ padding: 40, textAlign: 'center' }}>Loading...</div>}>
  {mode === 'library' && <LibraryView />}
  {mode === 'develop' && <DevelopView />}
  {mode === 'batch' && <BatchView />}
</Suspense>
```

- [ ] **Step 2: 验证 bundle 减小**

```bash
cd /home/gmw/Code/PhotoPipeline/frontend && npm run build 2>&1 | grep -E "dist/|kB"
```
Expected: 主 chunk 从 694 kB 减小（生成多个 chunk）

- [ ] **Step 3: 运行测试**

```bash
npx vitest run 2>&1 | tail -5
```
Expected: 全部通过

- [ ] **Step 4: 提交**

```bash
git add frontend/src/App.tsx
git commit -m "perf(cycle6): route-level code splitting with React.lazy"
```

#### T5-B: bench 硬化

- [ ] **Step 1: io_bench.rs — fixture 缺失时失败**

找到早退逻辑，改为 panic：

```rust
if !sample_path.exists() {
    panic!("benchmark fixture missing: {sample_path:?} — create tests/fixtures/sample.jpg first");
}
```

- [ ] **Step 2: dag_bench.rs — 真实 DAG 评估**

追加构建 10 节点 DAG 的 bench：

```rust
fn build_10_node_dag() -> DagGraph {
    // 输入节点 → exposure → levels → contrast → tone_curve → 输出
    // 共 10 个节点
}

#[bench]
fn evaluate_10_node_dag(b: &mut Bencher) {
    let graph = build_10_node_dag();
    b.iter(|| {
        graph.evaluate(&[]);
    });
}
```

- [ ] **Step 3: 验证编译**

```bash
cargo bench --no-run 2>&1 | tail -3
```
Expected: 编译成功

- [ ] **Step 4: 提交**

```bash
git add benches/io_bench.rs benches/dag_bench.rs
git commit -m "perf(cycle6): harden benches"
```

#### T5-C: 性能基线文档

- [ ] **Step 1: 运行 bench 记录数据**

```bash
cd /home/gmw/Code/PhotoPipeline && cargo bench 2>&1 | tail -40
```

- [ ] **Step 2: 记录 bundle 数据**

```bash
cd frontend && npm run build 2>&1 | grep -E "dist/|kB"
```

- [ ] **Step 3: 创建 docs/dev/benchmarks.md**

```markdown
# 性能基线

> 最后更新：2026-07-31
> 环境：Linux x86_64

## Rust 后端基准 (cargo bench)

### 算子性能
| 算子 | 路径 | 耗时 (ns/iter) |
|------|------|---------------|
| exposure | scalar | [实测] |
| ... | ... | ... |

### DAG 评估
| 场景 | 耗时 |
|------|------|
| 10 节点 DAG | [实测] |

## 前端 bundle

| Chunk | 大小 | gzip |
|-------|------|------|
| index-*.js | [实测] | [实测] |

## 目标对比

| 指标 | 当前 | 目标 |
|------|------|------|
| 首屏 JS | [实测] | < 500 kB |
| Exposure 算子 | [实测] | < 1 ms/MP |
```

- [ ] **Step 4: 更新 sidebar + 验证构建**

```bash
cd docs && npx vitepress build 2>&1 | tail -3
```
Expected: 通过

- [ ] **Step 5: 提交**

```bash
git add docs/dev/benchmarks.md docs/.vitepress/config.ts
git commit -m "docs(cycle6): add performance baseline with measured data"
```

#### T5 验收清单

```
☑ React.lazy — 主 chunk < 500 kB
☑ vitest 全部通过
☑ io_bench fixture 缺失时失败
☑ dag_bench 真实 DAG 评估
☑ benchmarks.md 含实测数据
☑ vitepress build 通过
```

---

## 验证矩阵

| # | 验证项 | 命令 | 预期 |
|---|--------|------|------|
| 1 | 文档构建 | `cd docs && npx vitepress build` | 通过 |
| 2 | 术语表 | `ls docs/guide/glossary.md` | 存在 |
| 3 | 57 命令 | `grep -c '^### ' docs/api/commands.md` | >= 57 |
| 4 | 命令签名 | `grep -c '**签名**' docs/api/commands.md` | >= 57 |
| 5 | 错误码表 | `grep -c '| ` docs/api/errors.md` | >= 10 |
| 6 | ApiError 解析 | `cd frontend && npx vitest run api.test.ts` | 通过 |
| 7 | 全部测试 | `npx vitest run` | 106+ PASS |
| 8 | TS 0 新增 | `npx tsc --noEmit 2>&1 | grep -c 'error TS'` | pre-existing 不变 |
| 9 | Rust 测试 | `cargo test -p imgcore-tui --features tauri-backend` | 通过 |
| 10 | 主 chunk | `npm run build 2>&1 | grep 'index-'` | < 500 kB |
| 11 | bench 编译 | `cargo bench --no-run` | 通过 |
| 12 | benchmarks.md | `ls docs/dev/benchmarks.md` | 存在 |
| 13 | 每页最后更新 | `grep -rl '最后更新' docs/guide/` | 全部页面 |

## Review 流程（严格执行）

```
每 Task 完成后:
  1. 运行 vitest + tsc + vitepress build 验证无回归
  2. 生成 review package: scripts/review-package BASE HEAD
  3. dispatch task reviewer — 文档 review 增加结构完整性检查
  4. Critical/Important → dispatch fix → re-review
  5. 通过后标记 ledger → 下一 Task
```
