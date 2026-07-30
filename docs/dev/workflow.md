# 开发工作流

本文档定义 imgcore 项目的日常开发循环、分支策略、PR 流程以及调试技巧。目标是让所有贡献者遵循一致的协作模式，减少沟通成本和合并冲突。

## 日常开发循环

```mermaid
flowchart LR
    A["拉取最新 main"] --> B["创建功能分支"]
    B --> C["编码实现"]
    C --> D{"频繁提交?"}
    D -->|是| E["git commit<br/>(Conventional Commits)"]
    D -->|否| C
    E --> C
    C --> F["cargo make check-quick"]
    F --> G{"编译+测试通过?"}
    G -->|否| C
    G -->|是| H["cargo make check"]
    H --> I{"全量检查通过?"}
    I -->|否| C
    I -->|是| J["推送分支"]
    J --> K["创建 PR"]
    K --> L["等待 CI 通过 + Review"]
    L --> M{"通过?"}
    M -->|否| C
    M -->|是| N["Squash Merge 到 main"]
```

### 标准开发循环

下面是每日开发的标准步骤：

#### 1. 同步主线

```bash
git checkout main
git pull origin main
```

确保基于最新的 `main` 分支开发。

#### 2. 创建分支

```bash
git checkout -b feat/my-feature
```

分支命名规范见下文"分支策略"章节。

#### 3. 编码与提交

遵循 [Conventional Commits](https://www.conventionalcommits.org/) 规范编写提交信息：

```
feat: 添加 XYZ 功能
fix: 修复 ABC 问题
refactor: 重构 DEF 模块
test: 添加 GHI 测试
docs: 更新 JKL 文档
```

#### 4. 快速验证

在开发过程中频繁运行快速检查：

```bash
cargo make check-quick
```

跳过格式化和 lint，仅运行编译和测试。理想情况下每次有意义的修改后都应运行。

#### 5. 全量检查

准备推送前运行全量检查：

```bash
cargo make check
```

这会在本地模拟 CI 的核心检查，避免因格式化、Clippy 警告或测试失败导致的 CI 驳回。

#### 6. 推送与创建 PR

```bash
git push -u origin feat/my-feature
```

然后在 GitHub 上创建 Pull Request。

### 前端专用开发

如果只需要调试前端 UI（不涉及 Rust 后端变更），可只启动前端开发服务器：

```bash
cargo make dev-frontend
```

这仅启动 Vite 开发服务器（端口 5173），无需 `cargo watch` 后台进程。修改前端代码后即时热替换，反馈更快。

## 分支策略

```mermaid
gitGraph
    commit id: "初始提交"
    branch feat/abc
    commit id: "feat: 添加A"
    commit id: "feat: 添加B"
    checkout main
    branch fix/def
    commit id: "fix: 修复C"
    checkout main
    merge feat/abc
    branch docs/readme
    commit id: "docs: 更新README"
    checkout main
    merge fix/def
    merge docs/readme
    branch refactor/ghi
    commit id: "refactor: 重构模块"
    checkout main
    merge refactor/ghi
```

### 分支命名规范

| 前缀 | 用途 | 示例 |
|------|------|------|
| `feat/` | 新功能 | `feat/histogram-widget` |
| `fix/` | 错误修复 | `fix/crash-on-empty-dir` |
| `refactor/` | 代码重构 | `refactor/dag-executor` |
| `test/` | 添加或修改测试 | `test/batch-parallel` |
| `docs/` | 文档更新 | `docs/dev-guide-2026` |
| `chore/` | 构建/工具/依赖 | `chore/bump-tauri-2.5` |
| `perf/` | 性能优化 | `perf/thumbnail-cache` |

### 分支生命周期

1. **创建**：从 `main` 拉出，命名遵循 `<type>/<short-description>`。
2. **活跃开发**：频繁推送，保持分支与 `main` 的同步（rebase 而非 merge）。
3. **Review**：CI 通过后邀请 review。
4. **合并**：使用 **Squash Merge** 到 `main`，保持主线历史线性清晰。
5. **删除**：合并后删除远程分支。

### 同步策略

在 PR review 期间如果 `main` 有新提交，使用 rebase 而非 merge 来同步：

```bash
git checkout feat/my-feature
git fetch origin main
git rebase origin/main
git push --force-with-lease
```

这样避免产生多余的 merge commit，保持提交历史线性。**仅在个人分支上使用 force push**，切勿在共享分支上执行。

## Pull Request 流程

```mermaid
sequenceDiagram
    participant Dev as 开发者
    participant GH as GitHub
    participant CI as CI (GitHub Actions)
    participant Reviewer as 审查者

    Dev->>GH: 推送分支
    Dev->>GH: 创建 PR（draft 或 ready）
    GH->>CI: 触发 CI 工作流
    CI->>CI: 运行 7 个 workflow
    CI-->>GH: 报告状态
    Dev->>Dev: 处理 CI 失败
    Dev->>GH: 请求 Review
    Reviewer->>GH: 审查代码
    Reviewer-->>Dev: 提交 Review 意见
    Dev->>Dev: 修改代码
    Dev->>GH: 更新分支
    Reviewer->>GH: Approve
    GH->>GH: Squash Merge
    GH->>Dev: 通知分支可删除
```

### PR 检查清单

提交 PR 前，开发者应逐项确认：

- [ ] 运行 `cargo make check` 全部通过
- [ ] 提交信息遵循 Conventional Commits 规范
- [ ] PR 标题格式：`<type>: <简短描述>`（例如 `feat: 添加直方图组件`）
- [ ] PR 描述包含变更动机、实现方式（1-2 句）以及关联 Issue 编号
- [ ] 新增公共 API 包含 Rustdoc 注释
- [ ] 前端新增组件包含 TypeScript 类型定义
- [ ] 新功能包含前端和/或后端测试
- [ ] 分支已 rebase 到最新 `main`
- [ ] 无明显代码重复或设计反模式
- [ ] 日志语句使用结构化字段（非字符串拼接）

### PR 标签

| 标签 | 含义 | 使用时机 |
|------|------|----------|
| `breaking` | 破坏性变更 | 修改了公共 API 签名或行为 |
| `bug` | 错误修复 | 修复已知 bug |
| `enhancement` | 功能增强 | 向后兼容的新增功能 |
| `documentation` | 文档 | 仅文档变更 |
| `good first issue` | 新手友好 | 适合新贡献者 |
| `needs review` | 待审查 | CI 通过后标记 |
| `blocked` | 被阻塞 | 依赖其他 PR 或 Issue |

### Review 流程

1. 开发者创建 PR 后，CI 自动运行。**CI 未全部通过前不进行人工审查**。
2. 开发者至少请求 1 名核心维护者 Review。
3. 审查者关注：正确性、测试覆盖、设计合理性、代码风格一致性。
4. 审查意见使用 GitHub Review 系统提交，分三个等级：
   - **Comment**：建议或问题（不阻塞合并）
   - **Request Changes**：必须修复的问题（阻塞合并）
   - **Approve**：批准合并
5. 所有 Request Changes 解决后，审查者重新 Approve。
6. 合并权由审查者或 PR 作者（在获得批准后）执行。

## 调试技巧

### Rust 后端调试

#### 使用 tracing 日志定位问题

imgcore 使用 `tracing` 生态系统进行结构化日志。运行时通过环境变量控制日志级别：

```bash
# 默认级别：imgcore=info,warn
RUST_LOG=imgcore=debug cargo run -p imgcore-tui

# 某个 crate 的详细日志
RUST_LOG=imgcore_dag=trace cargo run -p imgcore-tui

# 所有 crate 的 debug 日志（内容非常多）
RUST_LOG=debug cargo run -p imgcore-tui
```

日志级别优先级（由低到高）：`trace` > `debug` > `info` > `warn` > `error`。

#### 开发日志文件

在开发环境（`env = "dev"`）下，日志同时输出到终端和滚动文件：

```
logs/
└── imgcore.2026-07-19.log
```

使用 `log.sh` 创建的滚动 appender 按天分割日志文件，位于项目根目录的 `logs/` 目录。

#### 使用标准调试工具

```bash
# 使用 cargo watch 实时重编译（dev.sh 自动使用）
cargo watch -x "run -p imgcore-tui"

# 使用 gdb/lldb 调试崩溃
cargo build
rust-gdb target/debug/imgcore-tui
```

#### 测试调试

```bash
# 运行单个测试并显示 stdout
cargo test --workspace my_test_name -- --nocapture

# 运行特定 crate 的所有测试
cargo test -p imgcore-dag

# 使用 proptest 的调试模式
RUST_LOG=test=debug PROPTEST_VERBOSE=1 cargo test -p imgcore-dag
```

### 前端调试

#### Vite 开发服务器

运行 `cargo make dev` 或 `cargo make dev-frontend` 后，打开浏览器访问 `http://localhost:5173`。Vite 提供：

- **HMR（热模块替换）**：修改 React 组件后页面不刷新自动更新。
- **Source Map**：生产构建在 `TAURI_DEBUG` 环境下也生成 Source Map。
- **TypeScript 类型检查**：通过 `tsc --noEmit` 在构建前捕获类型错误。

#### 前端日志

前端日志系统实现为 `src/utils/logger.ts` 中的 `Logger` 类：

```typescript
// 开发环境：输出到浏览器 console
// 生产环境：通过 Tauri invoke 发送到 Rust 后端
const logger = new Logger();
logger.info('文件加载完成', { fileId: 'abc-123', size: 2048 });
logger.warn('缩略图生成超时', { fileId: 'abc-123' });
logger.error('DAG 执行失败', { pipelineId: 'p1', error: err.message });
```

| 方法 | 日志级别 | 开发环境输出 | 生产环境行为 |
|------|---------|-------------|-------------|
| `debug()` | DEBUG | `console.debug` | invoke `log_event` |
| `info()` | INFO | `console.info` | invoke `log_event` |
| `warn()` | WARN | `console.warn` | invoke `log_event` |
| `error()` | ERROR | `console.error` | invoke `log_event` |

生产环境中，日志通过 Tauri 命令 `log_event` 发送到 Rust 后端，由 `tracing` 子系统统一处理。

#### 使用 React DevTools

```bash
# 安装 React DevTools 浏览器扩展
# 然后在前端开发模式下打开浏览器控制台
```

配合 Zustand DevTools（已在 `subscribeWithSelector` 中间件中集成），可以实时观察 store 状态变更。

### E2E 测试调试

E2E 测试使用 Playwright，提供了多种调试方式：

```bash
# 带 UI 面板运行（可逐步执行、查看截图）
cargo make e2e-ui

# 调试模式（暂停在每个 `await page.pause()`）
cd frontend && npx playwright test --debug

# 查看测试报告（含截图和视频）
cd frontend && npx playwright show-report e2e-report/
```

E2E 测试架构包含 Watchdog 系统，自动监控应用状态：

| Watchdog | 用途 |
|----------|------|
| `ConsoleMonitor` | 捕获浏览器控制台错误 |
| `ProcessMonitor` | 监控后端进程是否存活 |
| `TimeoutWatchdog` | 全局超时保护 |
| `DOMMonitor` | 检测 UI 是否响应 |
| `BehaviorMonitor` | 监控用户操作后的行为变化 |
| `LogKeywordMonitor` | 检测日志中的关键错误词 |

## 容器开发环境

项目提供 Docker 开发容器的推荐配置。在项目根目录创建 `.devcontainer/` 即可使用 VS Code 的 Remote - Containers 扩展：

```json
{
  "name": "imgcore-dev",
  "image": "mcr.microsoft.com/devcontainers/rust:1-1-bookworm",
  "features": {
    "ghcr.io/devcontainers/features/node:1": { "version": "22" },
    "ghcr.io/devcontainers/features/common-utils:2": {}
  },
  "postCreateCommand": "sudo apt-get update && sudo apt-get install -y lcms2-dev libraw-dev libjxl-dev libheif-dev libdav1d-dev libwebkit2gtk-4.1-dev libxdo-dev && cargo install cargo-make && cd frontend && npm ci",
  "customizations": {
    "vscode": {
      "extensions": [
        "rust-lang.rust-analyzer",
        "tamasfe.even-better-toml",
        "dbaeumer.vscode-eslint",
        "esbenp.prettier-vscode"
      ]
    }
  }
}
```

### Git Hooks

项目推荐使用 `cargo make check` 作为 pre-push hook 的验证命令。在 `.git/hooks/pre-push` 中添加：

```bash
#!/bin/bash
exec cargo make check
```

也可使用 `husky`（前端）来管理 git hooks，但目前项目未强制要求。

## 处理常见问题

### 合并冲突解决

建议使用 rebase 策略减少冲突：

```bash
git checkout feat/my-feature
git fetch origin main
git rebase origin/main

# 如果发生冲突：
# 1. 手动解决冲突文件
# 2. git add <resolved-files>
# 3. git rebase --continue
# 4. 如果需要跳过：git rebase --skip

git push --force-with-lease
```

### CI 失败排查

1. 点击 GitHub PR 页面的 CI 失败详情链接。
2. 查看具体失败的 Job 和 Step。
3. 如果失败在 Rust 测试步骤，拉到 `cargo test --workspace` 输出末尾查看具体失败的测试和断言信息。
4. 如果失败在 E2E 步骤，下载 uploaded artifact 中的 `e2e-report-*` 查看截图和 Playwright report。
5. 在本地重现 CI 环境：
   ```bash
   # 使用与 CI 相同的方式运行
   cargo make check
   ```

### 性能分析

```bash
# 运行基准测试
cargo bench

# 使用 perf 进行 CPU 分析（Linux）
cargo build --release
perf record ./target/release/imgcore-tui --bench
perf report

# 使用火焰图
cargo install flamegraph
cargo flamegraph --bin imgcore-tui
```

## 下一步

- [CI/CD 管道](./ci-cd) — 理解 CI 自动化如何保证代码质量
- [日志系统](./logging) — 深入 tracing 调试技巧
- [代码规范](./conventions) — 命名、提交信息、Review 标准
