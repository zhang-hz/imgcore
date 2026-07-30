# 脚本体系

imgcore 围绕一套精心设计的脚本体系组织开发工作流，涵盖开发、质量检查、测试、清理和发布等全生命周期。本文档详解所有脚本的设计理念、使用方法和实现细节。

## 架构概览

```mermaid
graph TB
    CLI["cargo make <任务名>"] --> Makefile["Makefile.toml<br/>16 个任务定义"]
    Makefile --> scripts["scripts/ 目录"]
    scripts --> logsh["utils/log.sh<br/>统一日志输出"]
    scripts --> devsh["dev.sh<br/>开发模式"]
    scripts --> checksh["check.sh<br/>质量检查"]
    scripts --> testsh["test.sh<br/>测试运行"]
    scripts --> cleansh["clean.sh<br/>清理产物"]
    scripts --> releasesh["release.sh<br/>发布打包"]
    scripts --> verifysh["verify.sh<br/>快捷检查"]
    devsh --> cargo_watch["cargo watch<br/>后端热重载"]
    devsh --> vite["Vite dev server<br/>前端热重载"]
    checksh --> cargo_fmt["cargo fmt"]
    checksh --> cargo_clippy["cargo clippy"]
    checksh --> cargo_build["cargo build"]
    checksh --> cargo_test["cargo test"]
    checksh --> tsc["tsc --noEmit"]
    checksh --> eslint["ESLint"]
    checksh --> vitest["vitest run"]
    checksh --> vite_build["vite build"]
```

## Makefile.toml — 任务调度中枢

项目根目录的 `Makefile.toml` 是 `cargo-make` 的任务定义文件，定义了 16 个开发任务。所有任务通过 `cargo make <任务名>` 调用。

### 任务总览

| 任务名 | 类别 | 描述 | 依赖 |
|--------|------|------|------|
| `dev` | 开发 | 启动完整开发模式（前后端） | 无 |
| `dev-frontend` | 开发 | 仅启动前端开发服务器 | 无 |
| `check` | 质检 | 全量质量检查（9 步） | 无 |
| `check-quick` | 质检 | 快速检查（跳过格式化/Lint） | 无 |
| `test` | 测试 | 运行全部测试 | 无 |
| `test-rust` | 测试 | 仅运行 Rust 测试 | 无 |
| `test-frontend` | 测试 | 仅运行前端测试 | 无 |
| `test-no-tauri` | 测试 | 运行非 Tauri 依赖的 Rust 测试 | 无 |
| `test-fuzz` | 测试 | 运行模糊测试 | 无 |
| `clean` | 维护 | 清理构建产物 | 无 |
| `clean-deep` | 维护 | 深度清理（含 node_modules） | 无 |
| `e2e` | 测试 | 构建应用并运行 E2E 测试 | `build-release` |
| `e2e-ui` | 测试 | 运行 E2E 测试带 Playwright UI 面板 | 无 |
| `e2e-ci` | 测试 | CI 模式 E2E 测试 | `build-release` |
| `release` | 发布 | 构建发布产物 | 无 |
| `build-release` | 构建 | 构建 imgcore 发布二进制 | 无 |

### 任务详解

#### dev

```toml
[tasks.dev]
description = "Start development mode (backend + frontend)"
command = "scripts/dev.sh"
```

启动前后端并行开发模式。后端使用 `cargo watch` 监听文件变更自动重编译，前端使用 Vite dev server 提供热模块替换（HMR）。

#### dev-frontend

```toml
[tasks.dev-frontend]
description = "Start frontend dev server only"
command = "bash"
args = ["-c", "scripts/dev.sh --frontend-only"]
```

仅启动前端 Vite 开发服务器，适用于只需要调试 UI 的场景。

#### check

```toml
[tasks.check]
description = "Run full quality check"
command = "scripts/check.sh"
```

全量质量检查，是提交 PR 前必须通过的关卡。包含 9 个检查步骤（详见下文 check.sh 章节）。

#### check-quick

```toml
[tasks.check-quick]
description = "Quick check (skip format and lint)"
command = "bash"
args = ["-c", "SKIP_FMT=true SKIP_CLIPPY=true SKIP_LINT=true ./scripts/check.sh"]
```

快速模式：跳过格式化（`cargo fmt`）、Clippy 和 ESLint，适合开发中的快速验证。

#### test

委托 `scripts/test.sh`，默认运行 Rust 测试和前端测试。

#### clean / clean-deep

```toml
[tasks.clean-deep]
description = "Deep clean including node_modules"
command = "bash"
args = ["-c", "CLEAN_DEEP=true ./scripts/clean.sh"]
```

`clean-deep` 通过环境变量 `CLEAN_DEEP=true` 触发 `clean.sh` 中的深度清理逻辑，额外删除 `node_modules`。

#### e2e / e2e-ci

```toml
[tasks.e2e]
description = "Build app and run E2E tests"
dependencies = ["build-release"]
command = "bash"
args = ["-c", "cd frontend && npm run test:e2e"]
```

E2E 任务依赖 `build-release`，确保先构建 Release 二进制再启动测试。

## 脚本目录结构

```
scripts/
├── dev.sh          # 开发模式启动
├── check.sh        # 全量质量检查
├── test.sh         # 统一测试入口
├── clean.sh        # 清理构建产物
├── release.sh      # 发布打包
├── verify.sh       # 快捷检查（委托给 check.sh）
└── utils/
    └── log.sh      # 统一日志输出工具
```

## log.sh — 统一日志工具

所有脚本通过 `utils/log.sh` 输出格式统一的日志。该脚本检测终端是否支持 ANSI 颜色，在不支持的环境（如 CI 日志重定向）中自动降级为纯文本。

```bash
# scripts/utils/log.sh
if [[ -t 1 ]]; then
  RED='\033[0;31m'; GREEN='\033[0;32m'; YELLOW='\033[1;33m'
  CYAN='\033[0;36m'; GRAY='\033[2m'; NC='\033[0m'
else
  RED=''; GREEN=''; YELLOW=''; CYAN=''; GRAY=''; NC=''
fi

log_info()    { echo -e "${CYAN}[INFO]${NC}  $*"; }
log_ok()      { echo -e "${GREEN}[OK]${NC}    $*"; }
log_warn()    { echo -e "${YELLOW}[WARN]${NC} $*"; }
log_error()   { echo -e "${RED}[ERROR]${NC} $*"; }
log_step()    { echo -e "\n${CYAN}━━━ $* ━━━${NC}"; }
log_section() { echo -e "\n${GRAY}━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━${NC}"; }
```

### 使用方式

所有脚本统一通过 `source` 引入 log.sh：

```bash
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
source "$SCRIPT_DIR/utils/log.sh"

log_section
log_info "开始构建..."
log_step "步骤 1：编译"
# ... 编译命令 ...
log_ok "编译成功"
log_section
```

### 日志函数

| 函数 | 颜色 | 用途 |
|------|------|------|
| `log_info` | 青色 `[INFO]` | 常规信息 |
| `log_ok` | 绿色 `[OK]` | 成功确认 |
| `log_warn` | 黄色 `[WARN]` | 警告信息 |
| `log_error` | 红色 `[ERROR]` | 错误报告 |
| `log_step` | 青色带分隔线 | 步骤开始标记 |
| `log_section` | 灰色分隔线 | 区域分隔 |

### 环境变量控制

log.sh 自动根据 `-t` 检测是否为交互式终端：

- **交互式终端**：输出 ANSI 颜色代码，视觉清晰
- **非交互式环境**（CI 管道、日志重定向、管道链）：纯文本，无控制字符

这意味着 CI 日志中不会出现乱码的转义序列。

## dev.sh — 开发模式

`dev.sh` 并行启动后端和前端开发服务器，实现代码变更的实时反馈循环。

```bash
# scripts/dev.sh — 开发模式一键启动
set -e
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
source "$SCRIPT_DIR/utils/log.sh"

log_section
log_info "imgcore dev mode"
log_section

# 仅前端模式
if [[ "$1" == "--frontend-only" ]]; then
  log_step "Starting frontend only"
  cd "$SCRIPT_DIR/../frontend"
  npx vite dev
  exit 0
fi

# 后端监控
log_step "Building & watching backend"
cargo watch -x "run -p imgcore-tui" &
BE_PID=$!

# 前端 dev server
log_step "Starting frontend dev server"
cd "$SCRIPT_DIR/../frontend"
npx vite dev &
FE_PID=$!

log_section
log_info "BE PID: $BE_PID | FE PID: $FE_PID"
log_info "Press Ctrl+C to stop all"
log_section

trap "kill $BE_PID $FE_PID 2>/dev/null; exit 0" SIGINT SIGTERM
wait
```

### 工作流程

```mermaid
sequenceDiagram
    participant Dev as 开发者
    participant DM as cargo make dev
    participant DS as dev.sh
    participant BW as cargo watch
    participant Vite as Vite Dev Server
    participant Tauri as Tauri 窗口

    Dev->>DM: 运行 cargo make dev
    DM->>DS: 执行 scripts/dev.sh
    DS->>BW: 启动 cargo watch（后台）
    BW->>BW: 监听 src/ 变更
    DS->>Vite: 启动 npx vite dev（后台）
    Vite->>Vite: 监听 frontend/src/ 变更
    DS->>Dev: 显示 PID 信息
    Dev->>BW: 修改 Rust 代码
    BW->>Tauri: 自动重编译并重启
    Dev->>Vite: 修改前端代码
    Vite->>Vite: HMR 热替换模块
    Dev->>DS: Ctrl+C
    DS->>BW: SIGTERM 终止
    DS->>Vite: SIGTERM 终止
```

### 关键实现细节

1. **后台进程管理**：使用 `&` 将前后端进程置于后台，记录 PID。
2. **信号处理**：`trap` 捕获 `SIGINT` 和 `SIGTERM`，先终止子进程再退出，避免孤儿进程。
3. **cargo-watch 依赖**：需提前安装 `cargo install cargo-watch`。如果未安装，dev.sh 会报错退出。
4. **端口约定**：前端 Vite 固定使用 5173 端口（配置在 `vite.config.ts`），Tauri 通过 `devUrl` 连接。

## check.sh — 全量质量检查

`check.sh` 按顺序执行 9 个检查步骤，是 CI 中 `ci-linux.yml` 和 `ci-windows.yml` 的核心逻辑。任何一步失败则整体失败。

```bash
# scripts/check.sh — 全量质量检查
set -e
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
source "$SCRIPT_DIR/utils/log.sh"

TOTAL=9; PASSED=0; FAILED=0

check_step() {
  local num=$1 name=$2 cmd=$3
  log_step "[$num/$TOTAL] $name"
  if eval "$cmd"; then
    ((PASSED++))
    log_ok "$name"
  else
    ((FAILED++))
    log_error "$name FAILED"
    [[ "${SKIP_CONTINUE:-false}" != "true" ]] && exit 1
  fi
}
```

### 9 步检查流程

| 步骤 | 命令 | 环境变量跳过 | 说明 |
|------|------|-------------|------|
| 1 | `cargo fmt --all -- --check` | `SKIP_FMT` | Rust 代码格式化 |
| 2 | `cargo clippy --workspace --all-targets -- -D warnings` | `SKIP_CLIPPY` | Rust lint（warnings 视为错误） |
| 3 | `cargo build --workspace --all-targets` | `SKIP_BUILD` | 编译所有 target |
| 4 | `cargo test --workspace` | — | 运行所有 Rust 测试 |
| 5 | `cargo test -p imgcore-state -p imgcore-thumb -p imgcore-tasks` | `SKIP_NO_TAURI` | 非 Tauri 相关 crate 测试 |
| 6 | `npx tsc --noEmit` | — | TypeScript 类型检查 |
| 7 | `npx eslint src/` | `SKIP_LINT` | ESLint 代码质量 |
| 8 | `npx vitest run` | — | 前端单元测试 |
| 9 | `npx vite build` | — | 前端构建 |

### 环境变量控制

`check.sh` 支持通过环境变量跳过特定步骤，用于快速迭代或 CI 中分阶段执行：

| 环境变量 | 跳过步骤 | 使用场景 |
|----------|---------|----------|
| `SKIP_FMT=true` | Rust 格式化 | 开发中不想等待格式化 |
| `SKIP_CLIPPY=true` | Clippy | Clippy 在某些 CI 步骤中已单独运行 |
| `SKIP_BUILD=true` | Rust 编译 | 仅在需要测试时 |
| `SKIP_NO_TAURI=true` | 非 Tauri 测试 | Tauri 依赖不满足时 |
| `SKIP_LINT=true` | ESLint | 前端 lint 单独运行后 |
| `SKIP_CONTINUE=true` | 失败继续 | 收集所有检查结果而不中断 |

`SKIP_CONTINUE` 的行为与 `-k`（`--keep-going`）类似：即使某一步失败，仍继续后续步骤，最后报告汇总结果。

## test.sh — 统一测试入口

`test.sh` 提供统一测试入口，支持按类别运行不同测试套件。

```bash
arg="${1#--}"
case "${arg:-all}" in
  rust)       cargo test --workspace ;;
  frontend)   npx vitest run ;;
  no-tauri)   cargo test -p imgcore-state -p imgcore-thumb -p imgcore-tasks ;;
  fuzz)       cargo fuzz run schema_parser -- -runs=10000 ;;
  all|*)      cargo test --workspace && npx vitest run ;;
esac
```

### 使用方式

```bash
cargo make test          # 运行全部测试
cargo make test-rust     # 仅 Rust 测试
cargo make test-frontend # 仅前端测试
cargo make test-no-tauri # 不含 Tauri 后端的 Rust 测试
cargo make test-fuzz     # 模糊测试
```

### 为什么需要 test-no-tauri

某些 crate（如 `imgcore-tui` 的 `tauri-backend` feature）依赖 Tauri 运行时，在纯 Rust 测试环境中不可用。`test-no-tauri` 仅测试三个不依赖 Tauri 的 crate：`imgcore-state`、`imgcore-thumb` 和 `imgcore-tasks`。这允许在没有完整桌面环境的 CI runner 或开发容器中运行核心逻辑测试。

## clean.sh — 构建产物清理

```bash
# 标准清理
cargo make clean

# 深度清理（含 node_modules）
cargo make clean-deep
```

`clean.sh` 执行以下操作：

| 清理项 | 条件 | 命令 |
|--------|------|------|
| Rust 构建产物 | 始终 | `cargo clean` |
| Vite 构建输出 | 始终 | `rm -rf frontend/dist` |
| Vite 缓存 | 始终 | `rm -rf frontend/node_modules/.vite` |
| Rust 备份文件 | 始终 | `find . -name "*.rs.bk" -delete` |
| Cargo.lock 备份 | 始终 | `rm -f Cargo.lock.bak` |
| node_modules | `CLEAN_DEEP=true` | `rm -rf frontend/node_modules` |

## release.sh — 发布打包

`release.sh` 实现完整的发布工作流：版本 bump、质量检查、构建、打包和 tag 创建。

### 版本策略

支持四种 bump 类型：

```bash
cargo make release             # 默认 patch
cargo make release BUMP=minor  # minor 版本
cargo make release BUMP=major  # major 版本
# interactive 模式需直接运行脚本
bash scripts/release.sh interactive
```

### 工作流程

```mermaid
flowchart TD
    A["运行 release.sh"] --> B{"参数?"}
    B -->|patch/minor/major| C["自动计算新版本"]
    B -->|interactive| D["交互式输入版本"]
    C --> E["更新 Cargo.toml 版本号"]
    D --> E
    E --> F["更新 frontend/package.json 版本号"]
    F --> G["运行 check.sh 全量检查"]
    G --> H{"检查通过?"}
    H -->|否| I["报错退出"]
    H -->|是| J["cargo build --release"]
    J --> K["npm run build 前端"]
    K --> L["cargo tauri build（如可用）"]
    L --> M["生成 CHANGELOG 片段"]
    M --> N["git commit + tag"]
    N --> O["输出发布摘要"]
```

### 发布前提条件

1. **工作目录干净**：`git status --porcelain` 必须为空。未提交的变更会导致脚本退出。
2. **cargo-tauri 可用**：可选，用于生成桌面安装包（.deb / .AppImage）。
3. **Git tag 权限**：脚本执行 `git commit` 和 `git tag`，但不会自动 push。

### 发布产物

成功运行后，产物输出路径：

| 平台 | 产物路径 |
|------|----------|
| AppImage (Linux) | `crates/imgcore-tui/target/release/bundle/appimage/*.AppImage` |
| deb (Linux) | `crates/imgcore-tui/target/release/bundle/deb/*.deb` |
| 其他格式 | `crates/imgcore-tui/target/release/bundle/*/` |

## verify.sh — 快捷检查

`verify.sh` 是 `check.sh` 的别名，用于开发中的快速验证：

```bash
#!/bin/bash
set -e
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
exec "$SCRIPT_DIR/check.sh"
```

等同于直接运行 `scripts/check.sh`，保留相同的环境变量控制。

## 环境变量参考

所有脚本共同使用的环境变量：

| 变量 | 影响脚本 | 默认值 | 说明 |
|------|---------|--------|------|
| `SKIP_FMT` | check.sh | 空 | 设为 true 跳过 Rust 格式化检查 |
| `SKIP_CLIPPY` | check.sh | 空 | 设为 true 跳过 Clippy |
| `SKIP_BUILD` | check.sh | 空 | 设为 true 跳过 Rust 编译 |
| `SKIP_LINT` | check.sh | 空 | 设为 true 跳过 ESLint |
| `SKIP_NO_TAURI` | check.sh | 空 | 设为 true 跳过非 Tauri 测试 |
| `SKIP_CONTINUE` | check.sh | false | 设为 true 使失败不中断流程 |
| `CLEAN_DEEP` | clean.sh | 空 | 设为 true 深度清理 node_modules |

## 常见模式与最佳实践

### 开发循环中使用 check-quick

在开发过程中，每次保存后运行 `check-quick` 而非 `check`，可节省 60% 以上的时间：

```bash
cargo make check-quick
```

这跳过了格式化检查（步骤 1）、Clippy（步骤 2）和 ESLint（步骤 7），但保留了编译、测试和构建验证。

### CI 与本地的一致性

CI 中的 `ci-linux.yml` 执行的内容比 `check.sh` 更多：它在矩阵的多个 OS 版本上运行，还包含前端 typecheck 和 Tauri 构建验证。本地 `check.sh` 是对 CI 检查的**超集子集**——它涵盖了 CI 中的核心逻辑步骤。提交前运行 `check.sh` 能捕获绝大多数 CI 失败的原因。

### 添加新的 check 步骤

如需添加新的质量检查步骤，只需在 `check.sh` 的 `check_step` 链末尾追加一行：

```bash
[[ -z "$SKIP_NEW_CHECK" ]] && check_step 10 "New check" "your-command-here"
```

同时更新 `TOTAL` 变量。注意保持步骤编号连续。

### 日志最佳实践

所有脚本都通过 `source` 引入 `log.sh`，遵守以下原则：

1. **使用语义化日志函数**：`log_info`、`log_ok`、`log_warn`、`log_error` 而非裸 `echo`。
2. **步骤边界用 `log_step`**：标记一个阶段的开始，内部用 `log_info` 输出细节。
3. **区域分隔用 `log_section`**：在逻辑块前后调用，提升日志可读性。
4. **不在脚本内假设颜色支持**：log.sh 自动检测并降级。

## 与 CI/CD 的关系

脚本体系是 CI/CD 管道的本地等价物：

| CI 工作流 | 本地等效命令 | 差异 |
|-----------|-------------|------|
| CI Linux | `cargo make check` + `cargo check -p imgcore-tui` | CI 在矩阵多 OS 上运行 |
| CI Windows | 同上 | CI 在 Windows runner 上运行 |
| CI Frontend | `cd frontend && npm run build` | CI 仅前端相关 |
| CI E2E | `cargo make e2e` | CI 使用 Playwright JSON reporter |
| Fuzz | `cargo make test-fuzz` | CI 使用更多 runs（100k） |
| Coverage | `cargo llvm-cov` | CI 上传 lcov.info |

这种设计确保开发者可以在本地完全复现 CI 检查，减少因 CI 失败导致的来回推送。

## 下一步

- [开发工作流](./workflow) — 了解如何使用这些脚本组织日常开发
- [CI/CD 管道](./ci-cd) — 脚本在自动化流水线中的完整映射
