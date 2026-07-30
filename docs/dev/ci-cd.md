# CI/CD 管道

imgcore 使用 GitHub Actions 实现持续集成和持续部署，共定义了 9 个工作流文件。本文档详细说明每个工作流的触发条件、执行步骤和产出物。

## 工作流概览

```mermaid
flowchart TB
    subgraph Triggers[触发器]
        Push["push 到 main"]
        PR["pull_request"]
        Tag["tag: v*"]
        Schedule["schedule/cron"]
        Manual["workflow_dispatch"]
    end
    subgraph Workflows[工作流]
        CL["CI Linux<br/>2 OS 矩阵"]
        CW["CI Windows<br/>2 OS 矩阵"]
        CF["CI Frontend<br/>仅前端变更"]
        CE["CI E2E<br/>端到端测试"]
        CC["Coverage<br/>覆盖率报告"]
        Fuzz["Fuzz<br/>模糊测试"]
        San["Sanitizers<br/>ASAN/TSAN"]
        BN["Benchmarks<br/>性能基准"]
        Rel["Release<br/>发布构建"]
    end
    subgraph Artifacts[产物]
        Cov["lcov.info<br/>覆盖率数据"]
        E2E["e2e-report-*<br/>测试报告+截图"]
        Pkg["deb / AppImage<br/>安装包"]
    end

    Push --> CL
    Push --> CW
    PR --> CL
    PR --> CW
    PR --> CF
    PR --> CE
    PR --> CC
    Tag --> Rel
    Schedule --> Fuzz
    Schedule --> San
    Schedule --> BN
    Manual --> Fuzz
    Manual --> San
    CE --> E2E
    CC --> Cov
    Rel --> Pkg
```

### 工作流文件清单

| 文件名 | 触发条件 | 运行耗时 (约) | 并发数 |
|--------|---------|--------------|--------|
| `ci-linux.yml` | push (main) + PR | 8-12 min | 矩阵 2 |
| `ci-windows.yml` | push (main) + PR | 15-25 min | 矩阵 2 |
| `ci-frontend.yml` | PR (路径限定) | 2-3 min | 1 |
| `ci-e2e.yml` | PR (路径限定) + workflow_dispatch | 10-20 min | 1 |
| `ci-coverage.yml` | PR (仅 main) | 5-8 min | 1 |
| `fuzz.yml` | cron 每日 + workflow_dispatch | 30-60 min | 1 |
| `sanitizers.yml` | cron 每周 + workflow_dispatch | 20-40 min | 矩阵 2 |
| `benchmark-nightly.yml` | cron 每周 | 5-10 min | 1 |
| `release.yml` | tag v* | 10-15 min | 1 |

## CI Linux

```yaml
name: CI Linux
on:
  push:
    branches: [main]
  pull_request:
```

这是最全面的 CI 工作流，在 **两个 Ubuntu 版本**（22.04 和 24.04）上运行完整检查。

### 执行步骤

```mermaid
sequenceDiagram
    participant GH as GitHub
    participant Runner as ubuntu-24.04<br/>ubuntu-22.04
    participant Rust as Rust 工具链
    participant Node as Node 22

    GH->>Runner: 触发 CI Linux
    Runner->>Runner: actions/checkout@v4
    Runner->>Runner: dtolnay/rust-toolchain@stable
    Runner->>Runner: Swatinem/rust-cache@v2
    Runner->>Runner: apt install 图像库 + Tauri 依赖
    Runner->>Rust: cargo build --workspace --all-targets
    Rust-->>Runner: 编译产物
    Runner->>Rust: cargo test --workspace
    Rust-->>Runner: 测试报告
    Runner->>Rust: cargo clippy -- -D warnings
    Runner->>Rust: cargo fmt -- --check
    Runner->>Node: setup-node@v4 (node 22)
    Node-->>Runner: npm ci
    Runner->>Node: npx tsc --noEmit
    Runner->>Node: npx vitest run
    Runner->>Node: npx vite build
    Runner->>Rust: cargo check -p imgcore-tui (Tauri)
    Runner-->>GH: 状态报告
```

### 依赖缓存

使用 `Swatinem/rust-cache@v2` 缓存 Rust 编译产物，显著加速后续运行：

- 缓存 key 基于 `Cargo.lock`、Rust 版本和 OS
- 命中时节省约 60-80% 的编译时间
- 前端 `node_modules` 通过 `actions/setup-node@v4` 的 `cache: 'npm'` 缓存

### OS 矩阵策略

```yaml
strategy:
  matrix:
    os: [ubuntu-22.04, ubuntu-24.04]
```

两个版本并行测试确保跨发行版兼容性。22.04 的 GLibc 版本较低，可确保二进制在更广泛的 Linux 系统上可运行。

### 特殊步骤说明

- **cargo build --workspace --all-targets**：编译所有 crate 和所有 target（lib、bin、test、bench），确保没有编译警告。
- **Test SP3**：`cargo test -p imgcore-state -p imgcore-thumb -p imgcore-tasks` 专门测试 SP3 核心 crate（不依赖 Tauri 窗口）。
- **Build Tauri 2**：仅 `cargo check`（而非完整 `build`），验证 Tauri 集成编译通过即可。

## CI Windows

```yaml
name: CI Windows
on:
  push:
    branches: [main]
  pull_request:
```

Windows CI 在 **windows-2022** 和 **windows-2025** 两个版本上运行。与 Linux CI 的区别：

| 差异项 | Linux | Windows |
|--------|-------|---------|
| 系统依赖安装 | apt install | 无需（vcpkg 在构建时解析） |
| 前端缓存 | `cache: 'npm'` | 不使用 npm 缓存 |
| Tauri 构建 | `cargo check` | `cargo check`（WebView2 内置） |
| OS 矩阵 | ubuntu-22.04 / 24.04 | windows-2022 / 2025 |

Windows runner 无需通过包管理器安装图像库，因为 vcpkg 在构建脚本中自动下载和编译。这导致 Windows CI 通常比 Linux CI 耗时更长（约 15-25 分钟 vs 8-12 分钟），因为 vcpkg 需要从源码编译 C 库。

## CI Frontend

```yaml
name: CI Frontend
on:
  pull_request:
    paths:
      - 'frontend/**'
      - '.github/workflows/ci-frontend.yml'
```

这是一个 **路径触发** 的轻量级工作流，仅在前端文件变更时运行。包含 4 个步骤且全部在前端目录内完成，不涉及 Rust 工具链。

### 与 ci-linux.yml 中前端步骤的关系

`ci-linux.yml` 也运行前端检查（TypeScript typecheck、测试、构建），但 `ci-frontend.yml` 提供了一个更快速的反馈循环——它只在前端文件变更时触发，不需要等待 Rust 编译完成。

如果一个 PR 同时修改了 Rust 和前端代码，`ci-linux.yml` 和 `ci-frontend.yml` 会同时触发并并行运行。

## CI E2E

```yaml
name: CI E2E
on:
  pull_request:
    paths:
      - 'frontend/**'
      - 'crates/imgcore-tui/**'
      - 'crates/imgcore-ops-builtin/**'
      - 'Cargo.toml'
      - '.github/workflows/ci-e2e.yml'
  workflow_dispatch:
```

E2E 工作流是**最重量级**的 CI 管道，模拟真实用户操作验证桌面应用的完整行为。

### 架构

```mermaid
flowchart LR
    subgraph CI[CI Runner]
        App["imgcore-tui<br/>（Tauri 桌面窗口）"]
        Driver["tauri-driver<br/>（WebDriver 协议）"]
        PW["Playwright<br/>（E2E 测试脚本）"]
        WD["Watchdog<br/>（6 个监控器）"]
    end

    PW -->|WebDriver 命令| Driver
    Driver -->|窗口控制| App
    WD -->|监控状态| App
    WD -->|错误报告| PW

    subgraph Artifacts[Artifacts]
        Report["e2e-report/<br/>JSON 报告"]
        Screenshots["test-results/<br/>失败截图"]
    end

    PW -->|测试结果| Report
    PW -->|失败证据| Screenshots
```

### 执行流程

1. **安装系统依赖**：图像库 + Tauri 依赖（与 ci-linux.yml 相同）。
2. **安装 Playwright + tauri-driver**：
   ```bash
   npx playwright install chromium
   cargo install tauri-driver
   ```
3. **构建 Release 二进制**：`cargo build --release -p imgcore-tui`。
4. **启动 tauri-driver**：在后台运行，监听 4444 端口。
5. **运行 E2E 测试**：`npm run test:e2e:ci`，使用 JSON reporter。
6. **上传产物**：即使测试失败也上传，便于人工分析。

### 超时与重试

- Job 级别超时：`timeout-minutes: 30`。
- 测试步骤使用 `continue-on-error: true`，然后在后续步骤中手动检查结果——这样即使测试失败，也能完成产物上传。

### 手动触发

支持 `workflow_dispatch`，可在 GitHub UI 上手动触发生效测试——适用于验证基础设施变更后测试 E2E 管道本身。

## Coverage

```yaml
name: Coverage
on:
  pull_request:
    branches: [main]
```

覆盖率工作流在 PR 到 main 时触发，使用 `cargo-llvm-cov` 生成 LLVM 格式的覆盖率数据。

### 技术细节

- 使用 `dtolnay/rust-toolchain@stable` 并安装 `llvm-tools-preview` 组件。
- 安装 `cargo-llvm-cov`（一个 Rust 覆盖率工具）。
- 生成命令：`cargo llvm-cov --workspace --lcov --output-path lcov.info`。
- `--lcov` 格式可被大多数覆盖率可视化工具（如 VS Code Coverage Gutters、Coveralls、Codecov）解析。

### 产物

| 产物名 | 路径 | 用途 |
|--------|------|------|
| `coverage-report` | `lcov.info` | 覆盖率数据，可用于 PR 评论或外部仪表板 |

目前覆盖率数据作为 artifact 上传，未自动集成到 PR 评论中。后续可通过 `coverallsapp/github-action` 或 `codecov/codecov-action` 集成可视化。

## Fuzz

```yaml
name: Fuzz
on:
  workflow_dispatch:
  schedule:
    - cron: "0 3 * * *"
```

模糊测试工作流**每日凌晨 3 点 UTC 运行**，或通过 `workflow_dispatch` 手动触发。

### Fuzz 目标

| 目标 | 描述 | 输入数据 |
|------|------|----------|
| `schema_parser` | 测试 Schema 解析器 | 随机字节序列 |
| `manifest_parser` | 测试 Manifest 解析器 | 随机字节序列 |
| `dag_serde` | 测试 DAG 序列化/反序列化 | 随机 JSON |
| `abi_parser` | 测试插件 ABI 解析器 | 随机字节序列 |
| `exif_parser` | 测试 EXIF 数据解析 | 随机字节序列 |
| `color_space_lcms` | 测试 LCMS2 色彩空间转换 | 随机 ICC 配置 |
| `format_detector` | 测试文件格式检测 | 随机文件头字节 |
| `icc_parser` | 测试 ICC 配置文件解析 | 随机 ICC 数据 |
| `cube_lut_parser` | 测试 Cube LUT 文件解析 | 随机 LUT 数据 |

每个目标使用 `cargo fuzz` 运行 **100,000 次迭代**（`-runs=100000`），使用 `nightly` Rust 工具链。

### 为何 daily 而非 per-PR

模糊测试计算资源消耗大（每次运行约 30-60 分钟），不适合在每次 PR 时触发。每日运行加上手动触发机制，在发现问题和资源消耗之间取得平衡。

### 故障响应

当 `fuzz.yml` 检测到崩溃时，GitHub 会发送通知到仓库的告警邮箱。开发者应：

1. 查看 workflow 日志获取崩溃输入（corpus）。
2. 使用 `cargo fuzz replay <crash-file>` 在本地重现。
3. 修复问题后添加该输入到 corpus 作为回归测试。

## Sanitizers

```yaml
name: Sanitizers
on:
  workflow_dispatch:
  schedule:
    - cron: "0 4 * * 0"
```

Sanitizer 工作流**每周日凌晨 4 点 UTC 运行**，使用 Rust nightly 工具链编译并运行两种 sanitizer。

### AddressSanitizer (ASAN)

检测内存错误：缓冲区溢出、释放后使用、双重释放等。

```yaml
jobs:
  asan:
    name: AddressSanitizer
    env:
      RUSTFLAGS: "-Z sanitizer=address"
      ASAN_OPTIONS: "detect_odr_violation=0"
```

- `-Z sanitizer=address`：启用 ASAN（需要 nightly Rust）。
- `detect_odr_violation=0`：避免 Rust 和 C 库之间的 ODR 冲突导致的误报。

### ThreadSanitizer (TSAN)

检测数据竞争：

```yaml
jobs:
  tsan:
    name: ThreadSanitizer
    env:
      RUSTFLAGS: "-Z sanitizer=thread"
      TSAN_OPTIONS: "halt_on_error=1"
```

- `-Z sanitizer=thread`：启用 TSAN。
- `halt_on_error=1`：检测到数据竞争立即终止，防止后续干扰。

### 与 Fuzz 的关系

Sanitizers 和 Fuzz 是互补的安全性检测手段：

| 维度 | Fuzz | Sanitizers |
|------|------|------------|
| 发现的问题 | 崩溃（panic / 段错误） | 内存错误、数据竞争 |
| 输入数据 | 随机突变 | 现有测试用例 |
| 工具链 | nightly | nightly |
| 运行频率 | 每日 | 每周 |
| 耗时 | 30-60 min | 20-40 min |

## Benchmarks (Nightly)

```yaml
name: Benchmarks
on:
  schedule:
    - cron: "0 3 * * 0"
```

每周日凌晨 3 点 UTC 运行 `cargo bench`，执行所有基准测试。

### 基准测试套件

项目在 `benches/` 目录定义了 3 个基准测试：

| 文件 | 测试目标 | 关注指标 |
|------|---------|---------|
| `builtin_ops_bench.rs` | 内置算子性能 | 吞吐量（ops/sec） |
| `dag_bench.rs` | DAG 执行引擎 | 延迟与吞吐量 |
| `io_bench.rs` | 图像编解码 | 带宽与延迟 |

### 性能回归检测

目前基准测试结果作为 workflow 日志输出，未自动与历史数据对比。建议通过以下方式追踪性能变化：

1. 在仓库 Wiki 中记录每次的基准结果。
2. 使用 GitHub Actions 的 `benchmark-action/github-action-benchmark` 生成趋势图。
3. 设置阈值，当性能退化超过 X% 时自动标记 PR。

## Release

```yaml
name: Release
on:
  push:
    tags: ['v*']
```

发布工作流在推送 Git tag（格式 `v*`）时触发，自动化完整的发布管线。

### 触发流程

```mermaid
sequenceDiagram
    participant Dev as 开发者
    participant GH as GitHub
    participant Runner as Ubuntu Runner
    participant Art as Artifacts

    Dev->>GH: git push --tags (v0.2.0)
    GH->>Runner: 触发 Release workflow
    Runner->>Runner: 安装系统依赖
    Runner->>Runner: 安装 Node 22
    Runner->>Runner: npm ci + npm run build
    Runner->>Runner: cargo tauri build
    Runner->>Art: 上传安装包
    Runner->>GH: softprops/action-gh-release
    GH->>GH: 创建 GitHub Release
    GH->>Dev: Release 页面可用
```

### 构建产物

| 产物 | 路径 | 平台 |
|------|------|------|
| AppImage | `target/release/bundle/appimage/*.AppImage` | Linux |
| deb | `target/release/bundle/deb/*.deb` | Debian/Ubuntu |
| 其他 | `target/release/bundle/*/` | 取决于 targets |

### 发布前准备

在本地运行 `cargo make release`（或手动执行 `scripts/release.sh`）完成：

1. 版本号更新（Cargo.toml + package.json）
2. 全量质量检查
3. Release 构建
4. Git commit + tag

然后将 tag 推送到 GitHub 触发 Release workflow：

```bash
git push origin main
git push origin v0.2.0
```

### 产物上传策略

- **upload-artifact**：在上传步骤中保留所有 bundle 目录。这一步主要是为了在 UI 上即时可用。
- **action-gh-release**：将特定的 AppImage 和 deb 文件附加到 GitHub Release 页面，用户可以直接下载。

## 工作流依赖关系图

```mermaid
flowchart TD
    PUSH["git push main"] --> CL
    PUSH --> CW
    PR_CREATE["git PR 创建/更新"] --> CL
    PR_CREATE --> CW
    PR_CREATE --> CF
    PR_CREATE --> CE
    PR_CREATE --> CC
    TAG_PUSH["git push tag v*"] --> REL["Release"]
    CRON_DAILY["cron 每日 03:00"] --> FUZZ
    CRON_WEEKLY["cron 每周日 03:00"] --> BENCH["Benchmarks"]
    CRON_WEEKLY -- "cron 每周日 04:00" --> SAN["Sanitizers"]

    CL -- "ci-linux.yml" --> CHECKS["编译检查"]
    CW -- "ci-windows.yml" --> CHECKS
    CF -- "ci-frontend.yml" --> FE_CHECK["前端检查"]
    CE -- "ci-e2e.yml" --> E2E_CHECK["E2E 测试"]
    CC -- "ci-coverage.yml" --> COV_REPORT["覆盖率报告"]
    FUZZ -- "fuzz.yml" --> FUZZ_CHECK["模糊测试"]
    SAN -- "sanitizers.yml" --> MEM_CHECK["内存安全检查"]
    BENCH -- "benchmark-nightly.yml" --> PERF["性能基准"]
    REL -- "release.yml" --> PKG["安装包发布"]
```

### PR 场景的完整 CI 矩阵

当一个 PR 被创建或更新时，以下工作流会**并行**触发：

| 工作流 | 触发条件 | 并行度 |
|--------|---------|--------|
| `ci-linux.yml` | 总是 | 2 (OS 矩阵) |
| `ci-windows.yml` | 总是 | 2 (OS 矩阵) |
| `ci-frontend.yml` | 仅前端文件变更 | 1 |
| `ci-e2e.yml` | 特定路径变更 | 1 |
| `ci-coverage.yml` | PR 到 main | 1 |

最多 **7 个 job** 并行运行。PR 页面上的 CI 状态聚合显示所有这些 job 的结果。

### push 到 main 的场景

当推送直接到 main 分支时（通常通过 PR squash merge），只触发 `ci-linux.yml` 和 `ci-windows.yml`（共 4 个 job）。不触发 `ci-coverage.yml`（仅 PR）、`ci-frontend.yml`（仅 PR）和 `ci-e2e.yml`（仅 PR）。

## 环境变量与 Secrets

| Secret/Variable | 工作流 | 用途 |
|----------------|--------|------|
| `GITHUB_TOKEN` | 全部 | 自动提供的 API 令牌 |
| (无需额外 secrets) | 全部 | 所有依赖通过包管理器安装 |

项目目前不依赖任何 GitHub Actions secrets，所有依赖都可以通过公开的包管理器获取。

## 维护指南

### 添加新的工作流

1. 在 `.github/workflows/` 创建 `<name>.yml`。
2. 遵循现有的命名约定和 YAML 格式。
3. 明确指定 `on:` 触发条件。
4. 使用 `actions/checkout@v4` 和 `dtolnay/rust-toolchain@stable` 作为标准步骤。
5. 利用缓存加速（`Swatinem/rust-cache@v2`、`actions/setup-node` 的 `cache` 选项）。

### 修改现有工作流

1. 在 PR 中修改 workflow 文件。
2. 查看 PR 中 workflow 的改动如何影响 CI 行为——GitHub 会使用 PR 中的 workflow 文件（而非 main 上的）来运行该 PR 的 CI，这意味着你可以安全地测试 CI 变更。
3. 所有相关的 CI 检查通过后，再合并 PR。

### 成本优化

- `ci-e2e.yml`、`fuzz.yml` 和 `sanitizers.yml` 是计算最密集的工作流。
- `fuzz.yml` 和 `sanitizers.yml` 通过 cron 而非 per-PR 触发，避免不必要的成本。
- `ci-e2e.yml` 使用路径过滤，仅当受影响的代码变更时才触发。
- 所有工作流都使用 `ubuntu-24.04`（标准 runner），不使用更大的付费 runner。

## 下一步

- [脚本体系](./scripts) — 本地脚本与 CI 工作流的对应关系
- [开发工作流](./workflow) — 如何配合 CI 进行日常开发
- [测试设计](/testing/) — 测试策略与 E2E 测试设计
