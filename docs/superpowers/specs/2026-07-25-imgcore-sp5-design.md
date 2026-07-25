# imgcore SP5: Software Engineering Infrastructure — Design Spec

> **SP5 目标：** 将 imgcore 从"能跑"升级为"工程化专业软件"——开发脚本、全量日志、CI/CD、可测试性设计、E2E 自动化测试框架。

## 1. 概述

### 1.1 设计范围

SP4 完成了前端 GUI 构建，SP5 聚焦**软件工程化基础设施**：

| 模块 | 内容 | 优先级 |
|------|------|--------|
| **M1 开发脚本体系** | dev.sh / check.sh / test.sh / clean.sh + cargo-make | P0 |
| **M3 CI 增强** | 前端 CI 接入、覆盖度报告、E2E CI workflow | P0 |
| **E2E 测试框架** | Playwright + tauri-driver + Watchdog 守护引擎 | P0 |
| **M2 全量日志** | tracing 结构化日志（文件/终端/JSON） | P1 |
| **M4 发布/打包** | release 脚本、CI release workflow | P1 |
| **M5 可测试性** | 组件测试补充、proptest 扩展、测试辅助 | P1 |

### 1.2 架构总览

```
┌──────────────────────────────────────────────────────────────┐
│  开发者工作流                                                 │
│  cargo make dev      → 本地开发                              │
│  cargo make check    → 提交前全量检查（后端+前端+E2E）        │
│  cargo make test     → 运行全部测试                           │
│  cargo make release  → 构建发布产物                           │
│  npm run test:e2e    → E2E 测试（窗口可见模式）               │
└──────────────────────────────────────────────────────────────┘
```

### 1.3 核心原则

- **降级即错误：** 静默降级（无声的错误结果）视为严重缺陷
- **测试即门禁：** 所有代码变更必须通过全量检查
- **版本一致：** E2E 测试版本必须与构建的应用版本匹配
- **用户可见：** E2E 测试默认在可见窗口中运行，用户肉眼监控

---

## 2. M1: Dev Scripts 开发脚本体系

### 2.1 文件结构

```
scripts/
├── dev.sh                # 开发模式一键启动
├── check.sh              # 全量质量检查
├── test.sh               # 统一测试入口
├── clean.sh              # 清理构建产物
├── release.sh            # 发布打包
├── utils/
│   └── log.sh            # 统一日志输出工具
Makefile.toml              # cargo-make 任务编排
```

### 2.2 前置依赖

```bash
cargo install cargo-make
```

### 2.3 脚本设计

#### `cargo make dev` / `scripts/dev.sh`

启动开发模式：并行运行 Rust 后端 + Vite 前端。

```bash
# 用法
cargo make dev
cargo make dev-frontend-only   # 仅前端
```

**流程：**
1. 检查系统依赖（vite, node, rustc）
2. 启动 `cargo watch -x "run -p imgcore-tui"`（热重载后端）
3. 并行启动 `cd frontend && vite dev`
4. 输出访问 URL 和快捷键提示

**预期输出：**
```
🚀 imgcore dev mode
━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
[BE]  Building & watching: cargo run -p imgcore-tui
[FE]  Vite dev server:     http://localhost:5173
━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
```

#### `cargo make check` / `scripts/check.sh`

全量质量检查，CI 也用此脚本。9 个检查步骤按顺序执行：

| # | 步骤 | 命令 | 耗时 |
|---|------|------|------|
| 1 | Rust 格式化 | `cargo fmt --all -- --check` | ~1s |
| 2 | Rust clippy | `cargo clippy --workspace --all-targets -- -D warnings` | ~60s |
| 3 | Rust 构建 | `cargo build --workspace --all-targets` | ~90s |
| 4 | Rust 测试 | `cargo test --workspace` | ~30s |
| 5 | 非 Tauri 测试 | `cargo test -p imgcore-state -p imgcore-thumb -p imgcore-tasks` | ~10s |
| 6 | TS 类型检查 | `cd frontend && npx tsc --noEmit` | ~8s |
| 7 | ESLint | `cd frontend && npx eslint src/` | ~5s |
| 8 | 前端测试 | `cd frontend && npx vitest run` | ~4s |
| 9 | 前端构建 | `cd frontend && npx vite build` | ~3s |

**预期输出：**
```
⚠️  imgcore check v0.1.0
━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
[1/9]  Rust format .............. ✅
[2/9]  Rust clippy .............. ✅
...
━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
✓ All checks passed
```

支持 `SKIP_FMT=true` / `SKIP_CLIPPY=true` 等环境变量跳过特定步骤。

#### `cargo make test` / `scripts/test.sh`

统一测试入口，支持子命令：

```bash
cargo make test                  # 全部
cargo make test-rust             # 仅 Rust
cargo make test-frontend         # 仅前端
cargo make test-no-tauri         # 非 Tauri（无桌面环境）
cargo make test-fuzz             # 模糊测试
```

#### `cargo make clean` / `scripts/clean.sh`

```bash
cargo make clean                 # 标准清理
CLEAN_DEEP=true cargo make clean # 深度清理（含 cargo 缓存）
```

清理：`target/`、`frontend/dist/`、`.vite/`、`*.rs.bk`、`Cargo.lock.bak`

#### `utils/log.sh`

所有脚本共享的统一日志输出，支持颜色输出（终端）和纯文本（CI 管道）。

```bash
log_info "message"    # [INFO]
log_ok   "message"    # [OK]
log_warn "message"    # [WARN]
log_error "message"   # [ERROR]
log_step "message"    # ━━━ Step ━━━
```

#### Makefile.toml

```toml
[tasks.dev]
description = "Start development mode"
command = "scripts/dev.sh"

[tasks.check]
description = "Run full quality check"
command = "scripts/check.sh"

[tasks.test]
description = "Run all tests"
command = "scripts/test.sh"

[tasks.e2e]
description = "Build app and run E2E tests"
dependencies = ["build-release"]
script = "cd frontend && npm run test:e2e"

[tasks.release]
description = "Build release artifacts"
command = "scripts/release.sh"
```

---

## 3. M2: Observability / Full Logging

### 3.1 日志架构

```
┌─────────────────────────────────────┐
│  Rust tracing 层                     │
│  tracing + tracing-subscriber       │
│  结构化日志 (JSON) + 终端彩色输出     │
└──────┬──────────┬──────────┬────────┘
       │          │          │
       ▼          ▼          ▼
  文件日志     终端输出   Tauri 事件
  (滚动文件)  (彩色human) →
                          └→ 前端日志收集
```

### 3.2 日志级别策略

| 环境 | 级别 | 输出 | 文件 |
|------|------|------|------|
| dev | DEBUG | 终端（彩色）+ 文件 | `logs/dev/{date}.json` |
| CI | INFO | 终端 | 无文件 |
| release | INFO | 文件（JSON）+ 终端 | `logs/{date}.json`, 100MB×3 滚动 |

### 3.3 实现（crates/imgcore-tui/src/logging.rs）

```rust
pub fn init_logging(env: &str) -> Result<()> {
    let filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new("imgcore=info,warn"));

    let subscriber = tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_target(true)
        .with_thread_ids(true)
        .with_file(true)
        .with_line_number(true);

    match env {
        "dev" => {
            let file_appender = rolling::daily("logs", "imgcore.log");
            subscriber
                .with_writer(file_appender)
                .json()
                .init();
        }
        "production" => {
            let file_appender = rolling::daily("logs", "imgcore.log");
            subscriber
                .with_writer(file_appender)
                .json()
                .init();
        }
        _ => subscriber.init(),
    }
    Ok(())
}
```

### 3.4 前端日志集成

```typescript
// frontend/src/utils/logger.ts
export function logToBackend(
  level: 'DEBUG' | 'INFO' | 'WARN' | 'ERROR',
  message: string,
  meta?: Record<string, unknown>
) {
  if (import.meta.env.DEV) {
    const fn = level === 'ERROR' ? console.error : console.warn : console.log;
    fn(`[imgcore] ${message}`, meta ?? '');
    return;
  }
  invoke('log_event', { level, message, meta: meta ?? {} });
}
```

### 3.5 全量日志定义

不是"什么都打日志"，而是：
- **有结构：** JSON 格式，可被工具解析（grep, jq, Loki）
- **有级别：** DEBUG / INFO / WARN / ERROR
- **可查询：** `tail -f logs/*.json | jq 'select(.level == "ERROR")'`
- **不丢关键信息：** 未捕获 panic、Tauri 命令调用/返回、批处理任务的起止

---

## 4. M3: CI Enhancement

### 4.1 CI 矩阵

| CI | 当前 | 目标 |
|----|------|------|
| ci-linux.yml | 仅后端 | 后端 + 前端构建/测试 + 缓存优化 |
| ci-windows.yml | 仅后端 | 同上 |
| ci-frontend.yml | ❌ 无 | ✅ PR 触发仅前端检查（40s） |
| ci-coverage.yml | ❌ 无 | ✅ 覆盖度报告（非门禁） |
| ci-e2e.yml | ❌ 无 | ✅ E2E 测试（信息性） |
| release.yml | ❌ 无 | ✅ tag 触发自动发布 |
| fuzz.yml | ✅ | 不变 |
| sanitizers.yml | ✅ | 不变 |
| benchmark-nightly.yml | ✅ | 不变 |

### 4.2 ci-linux.yml 增强

在现有步骤中追加前端检查：

```yaml
- uses: actions/setup-node@v4
  with: { node-version: '22', cache: 'npm', cache-dependency-path: frontend/package-lock.json }
- working-directory: ./frontend
  run: |
    npm ci
    npx tsc --noEmit
    npx eslint src/
    npx vitest run
    npx vite build
```

### 4.3 ci-frontend.yml（新增）

仅在 `frontend/**` 变更时触发，约 40s 完成。

```yaml
name: CI Frontend
on:
  pull_request:
    paths: ['frontend/**', '.github/workflows/ci-frontend.yml']
jobs:
  frontend:
    runs-on: ubuntu-24.04
    steps:
      - uses: actions/checkout@v4
      - uses: actions/setup-node@v4
        with: { node-version: '22', cache: 'npm', cache-dependency-path: frontend/package-lock.json }
      - run: npm ci
        working-directory: ./frontend
      - run: npx tsc --noEmit
        working-directory: ./frontend
      - run: npx eslint src/
        working-directory: ./frontend
      - run: npx vitest run
        working-directory: ./frontend
      - run: npx vite build
        working-directory: ./frontend
```

### 4.4 ci-coverage.yml（新增）

```yaml
name: Coverage
on: { pull_request: { branches: [main] } }
jobs:
  coverage:
    runs-on: ubuntu-24.04
    steps:
      - uses: actions/checkout@v4
      - uses: dtolnay/rust-toolchain@stable
        with: { components: llvm-tools-preview }
      - run: cargo install cargo-llvm-cov
      - run: cargo llvm-cov --workspace --lcov --output-path lcov.info
      - uses: actions/upload-artifact@v4
        with: { name: coverage-report, path: lcov.info }
```

覆盖度报告仅作为 PR comment 参考，不设门禁。

---

## 5. Release / Packaging (M4)

### 5.1 `scripts/release.sh`

```bash
./scripts/release.sh              # 交互式发布
./scripts/release.sh --patch      # 自动 bump patch
./scripts/release.sh --minor      # 自动 bump minor
```

**流程：**
1. 检查 git clean / 当前分支
2. 版本 bump（Cargo.toml + frontend/package.json）
3. 运行全量 check
4. `cargo build --release`
5. `npm run build`（前端）
6. `cargo tauri build`
7. 生成 CHANGELOG 片段（`git log --oneline` 从上个 tag）
8. 创建 git tag（`v0.2.0`）
9. 输出产物路径

**预期输出：**
```
📦  imgcore release v0.2.0
━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
[1/6]  Version bump ............ 0.1.0 → 0.2.0 ✅
[2/6]  Full check .............. ✅
[3/6]  Rust build --release .... ✅
[4/6]  Frontend build .......... ✅
[5/6]  Tauri bundle ............ ✅
[6/6]  Tag v0.2.0 .............. ✅
━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
📎  build/imgcore_0.2.0_amd64.AppImage
📎  build/imgcore_0.2.0_amd64.deb
```

### 5.2 CI Release Workflow

```yaml
name: Release
on: { push: { tags: ['v*'] } }
jobs:
  release:
    runs-on: ubuntu-24.04
    steps:
      - uses: actions/checkout@v4
      - uses: dtolnay/rust-toolchain@stable
      - uses: Swatinem/rust-cache@v2
      - name: Install deps
        run: sudo apt-get install -y lcms2-dev libraw-dev libjxl-dev libheif-dev libdav1d-dev libwebkit2gtk-4.1-dev libxdo-dev libssl-dev libayatana-appindicator3-dev librsvg2-dev
      - uses: actions/setup-node@v4
        with: { node-version: '22' }
      - run: npm ci && npm run build
        working-directory: ./frontend
      - run: cargo tauri build
      - uses: actions/upload-artifact@v4
        with: { name: 'imgcore-${{ runner.os }}', path: 'src-tauri/target/release/bundle/*/' }
      - uses: softprops/action-gh-release@v2
        with:
          files: |
            src-tauri/target/release/bundle/appimage/*.AppImage
            src-tauri/target/release/bundle/deb/*.deb
```

---

## 6. E2E Test Framework (核心设计)

### 6.1 架构

**设计理念：** E2E 测试操控真实构建的 imgcore 桌面应用（Tauri 窗口可见），用户肉眼看着窗口被自动操作。测试框架并行运行 Watchdog 守护引擎，实时检测错误和非预期行为。

**技术栈：**
- **测试运行：** Playwright + tauri-driver（WebDriver）
- **窗口模式：** 默认可见（用户监控），CI 模式可选 headless
- **监控守护：** Watchdog 六路并行监控器
- **报告生成：** HTML + JSON + 截图 + DOM 快照 + Trace

**物理部署：**

```
┌──────────────────────────────┐  ┌──────────────────────────────┐
│  imgcore 应用窗口 (可见)      │  │  终端/仪表盘                  │
│  (由 Playwright 自动操控)     │  │  • 测试进度                  │
│                              │  │  • 实时日志                  │
│  - 鼠标自动移动/点击          │  │  • Watchdog 告警             │
│  - 滑块自动拖动              │  │  • 截图流                    │
│  - DAG 自动添加节点          │  │  • 降级检测报告               │
│  - 预览实时更新              │  └──────────────────────────────┘
└──────────────────────────────┘
```

### 6.2 命令行接口

```json
{
  "scripts": {
    "test:e2e":           "playwright test --project=imgcore-e2e",
    "test:e2e:ui":        "playwright test --ui --project=imgcore-e2e",
    "test:e2e:debug":     "playwright test --debug --project=imgcore-e2e",
    "test:e2e:ci":        "playwright test --project=imgcore-e2e --reporter=json",
    "test:e2e:report":    "playwright show-report e2e-report/"
  }
}
```

### 6.3 测试文件结构

```
frontend/e2e/
├── playwright.config.ts
├── global-setup.ts           # 构建 + 启动 app + tauri-driver
├── global-teardown.ts        # 关闭 app + 收集报告
├── version.ts                # E2E 测试版本号
├── fixtures/
│   ├── test-images/          # E2E 测试图片
│   └── test-pipelines/       # 管道模板
├── watchdog/
│   ├── Watchdog.ts           # 主控制器
│   ├── ConsoleMonitor.ts     # M1
│   ├── ProcessMonitor.ts     # M2
│   ├── TimeoutWatchdog.ts    # M3
│   ├── DOMMonitor.ts         # M4
│   ├── LogKeywordMonitor.ts  # M5
│   └── BehaviorMonitor.ts    # M6 (降级检测)
├── helpers/
│   ├── app.ts                # 自定义 Playwright fixture
│   ├── assertions.ts         # 自定义断言
│   └── degradation.ts        # 降级检测辅助
└── specs/                    # 22 个测试文件
```

### 6.4 测试清单

22 个测试文件覆盖 308 项验证点：

| 文件 | 覆盖 | 项数 |
|------|------|------|
| A1_app.spec.ts | 启动/空状态/模式切换 | 7 |
| A2_file.spec.ts | 文件操作 | 16 |
| A3_filmstrip.spec.ts | 胶片条 | 15 |
| A4_preview.spec.ts | 预览 | 13 |
| A5_pipeline.spec.ts | 管道编辑器 | 24 |
| A6_params.spec.ts | 参数面板 | 16 |
| A7_override.spec.ts | Override 系统 | 10 |
| A8_plugin.spec.ts | 插件系统 | 17 |
| A9_batch.spec.ts | 批处理 | 22 |
| B1_schema.spec.ts | Schema 参数验证 | 21 |
| B2_pipeline_val.spec.ts | 管道结构验证 | 18 |
| B3_runtime.spec.ts | 节点运行时状态 | 9 |
| B4_prebatch.spec.ts | 批处理前验证 | 13 |
| C1_visual_result.spec.ts | 视觉结果 | 11 |
| C2_compute_result.spec.ts | 计算结果 | 10 |
| C3_composition.spec.ts | 管道组合结果 | 8 |
| C4_override_result.spec.ts | Override 结果 | 6 |
| C5_output_file.spec.ts | 输出文件 | 10 |
| C6_error_result.spec.ts | 错误结果 | 9 |
| D1_error_recovery.spec.ts | 错误恢复 | 11 |
| D2_edge_cases.spec.ts | 边界情况 | 10 |
| Z1_degradation.spec.ts | 降级专项 | 39 |
| **合计** | | **308** |

### 6.5 验证清单

完整的 308 项验证点按 4 大类 15 子类组织：

#### A: 用户操作 (133 项)
**A1 文件操作 (16):** 打开单图、打开文件夹、OS 拖放、移除、排序、过滤、导航、单选/多选、清空选择、不支持格式、损坏文件、超大文件、外部删除、重新扫描、空库、非图片拒绝

**A2 预览 (13):** 渲染大图、空状态、Loading、错误占位、放大、缩小、Fit、1:1、平移、滑条、快捷键、Before/After 切换、分割视图

**A3 胶片条 (15):** 网格视图、列表视图、缩略图尺寸、滚动、点击选中、右键菜单、多选、排序、过滤、搜索、清除过滤、Loading、失败占位、空文件夹

**A4 管道编辑器 DAG (24):** 空画布提示、拖入节点、双击添加、选中、拖拽移动、删除节点、连接、删除连线、框选、复制粘贴、撤销重做、清空、加载模板、保存模板、启用/禁用、自动排列、Minimap、缩放、Fit View、对齐网格、无效连接、类型拒绝、脏标记、参数面板联动

**A5 参数面板 (16):** 空状态、选中显示、滑块拖动、数值输入、布尔切换、枚举选择、文本输入、文件路径、色调曲线、复位默认、插件头部、启用/禁用、折叠/展开、滚动、无效值、越界裁剪

**A6 Override (10):** 单图级、分组级、批处理级、继承值、指示点状态、表达式 Override、清除、作用域切换、冲突解决、隔离性

**A7 批处理 (22):** 进入模式、选择图片、创建任务、开始、暂停、恢复、取消、重试、重试全部、进度条、逐项状态、日志、日志过滤、清空、空队列、全部完成、部分失败、无管道阻止、无效路径阻止、磁盘警告、预计时间、中断确认

**A8 插件系统 (17):** 打开/关闭、分类浏览、搜索、无结果、卡片详情、展开查看、空分类、折叠/展开、加载中、加载失败、拖出、投放成功、投放拒绝、双击添加、重复节点、刷新列表、异常隔离

#### B: Schema & 验证 (61 项)
**B1 Schema 验证 (21):** 滑块 min/max 裁剪、非数字、数值修正、文本超长、必填空值、路径无效、无权限、枚举必填、曲线点超限、x 不单调、无默认值、防抖、Schema 加载成功/失败/版本不兼容/未知控件/0参数/动态更新/推断失败

**B2 管道结构验证 (18):** 空管道、单节点、串联链、多分支、多输入合并、断开节点、自环、循环依赖、孤立子图、接口占用、上游删除断连、下游删除断连、旁路、拓扑重排、验证通过、验证失败、保存加载一致、失效节点

**B3 节点运行时 (9):** idle、processing、done、error、disabled、waiting、cached、dirty 标记、批处理实时更新

**B4 批处理前验证 (13):** 空管道阻止、循环阻止、断连警告、无图片阻止、路径无效阻止、权限阻止、磁盘不足、超限、文件不存在、格式不支持、全部无效、模板缺省、Override 冲突

#### C: 结果验证 (54 项)
**C1 视觉 (11):** 参数→实时更新、Before/After 切换、分割对比、曝光变亮、S 曲线对比度、白平衡色温、裁剪框、100% 查看、管道输出、禁用回退、重新启用

**C2 计算结果 (10):** 曝光度 +1EV 亮度倍增、-1EV 减半、色阶黑点裁切、白点裁切、裁剪尺寸、旋转宽高互换、色彩空间 ICC、确定性、黑白 R=G=B、恒等变换

**C3 管道组合 (8):** 顺序依赖（A→B ≠ B→A）、移除节点、禁用节点、插入节点、单图=批处理结果、默认=输入、重复节点叠加

**C4 Override 结果 (6):** 图片级隔离、无 override 不变、分组全生效、图片覆盖分组、清除恢复、跨组隔离

**C5 输出文件 (10):** JPEG/PNG/TIFF 识别、像素尺寸、文件大小范围、路径正确、EXIF 保留/清除、文件名模式、覆盖确认、外部可打开

**C6 错误结果 (9):** 越界裁剪不崩溃、无效参数友好提示、循环错误提示、超大图不卡死、内存不足降级、磁盘不足预热、后端异常+重试、未保存提示、节点删除一致性

#### D: 错误 & 边界 (21 项)
**D1 错误恢复 (11):** invoke 失败、event 丢失、文件系统错误、权限拒绝、磁盘满、插件不存在、参数验证错误、管道验证定位、循环检测、安全启动、状态损坏

**D2 边界情况 (10):** 超大型库、重复点击、外部重命名、特殊字符、超长路径、损坏状态文件、休眠/唤醒、显示器插拔、最小化恢复、多实例

---

## 7. Watchdog 守护引擎

### 7.1 架构

Watchdog 与测试并行运行，发现异常立即终止测试。

```
┌────────────────────────────────────────────┐
│  Test Executor (Playwright)                │
│  step 1 → step 2 → step 3 → ...           │
└──────────────────┬─────────────────────────┘
                   │ 并行
┌──────────────────▼─────────────────────────┐
│  🛡️ Watchdog Guardian                       │
│  ┌──────┐ ┌──────┐ ┌──────┐ ┌──────┐      │
│  │ M1   │ │ M2   │ │ M3   │ │ M4   │      │
│  │Console│ │Process│ │Timeout│ │DOM   │      │
│  └──────┘ └──────┘ └──────┘ └──────┘      │
│  ┌──────┐ ┌──────┐                        │
│  │ M5   │ │ M6   │ ← 降级检测引擎          │
│  │Keyword│ │Behavior│  12条降级规则         │
│  └──────┘ └──────┘                        │
└──────────────────┬─────────────────────────┘
                   │ 触发
┌──────────────────▼─────────────────────────┐
│  终止策略                                    │
│  HARD → CRITICAL（kill 进程）               │
│  SOFT → ERROR/TIMEOUT/ANOMALY              │
│  CONTINUE → WARN（标记但不停止）             │
└────────────────────────────────────────────┘
```

### 7.2 六路监控器

#### M1: Console 错误监控
- 拦截 `console.error()` 调用
- 拦截 `window.onerror` 未捕获异常
- 拦截未捕获 Promise 拒绝
- 触发级别: **ERROR → 软终止**

#### M2: 进程健康监控
- Tauri 进程 PID 存活检测（每秒）
- WebDriver 连接健康检查（每 2 秒）
- 内存泄漏趋势分析（RSS 连续增长）
- 触发级别: **CRITICAL → 硬终止**

#### M3: 超时看门狗
- 单步操作: 15s
- 单测试: 60s
- 应用启动: 30s
- 预览更新等待: 5s
- 触发级别: **TIMEOUT → 软终止**

#### M4: DOM 异常监控
- 注入 MutationObserver 检测 React Error Boundary
- 检测意外弹窗（`role="alertdialog"`）
- 检测错误类元素（`.error-message`）
- 触发级别: **WARN+**

#### M5: 日志关键字监控
- 🔴 panic / unreachable / abort → CRITICAL
- 🔴 OOM / out of memory → CRITICAL
- 🟡 failed / error / exception → WARN
- 🟡 timeout / timed out → TIMEOUT
- 可配置模式匹配

#### M6: 非预期行为检测 (降级检测引擎)

**12 条降级规则：**

| # | 规则 | 检测方法 |
|---|------|---------|
| 1 | 操作后 UI 无变化 | DOM 快照指纹比对（digest 不变） |
| 2 | 滑块值变预览不变 | 预览 `data-hash` 3s 内未更新 |
| 3 | 状态切换无效 | action 前后 `stateCheck()` 相同 |
| 4 | 参数修改结果不变 | `resultChecker()` 返回 false |
| 5 | 元素交互无响应 | click 后元素类/属性/文本不变 |
| 6 | 页面崩溃静默 | `page.on('crash')` 检测 |
| 7 | Console error 被忽略 | console.error → Watchdog 路由 |
| 8 | 预期元素未出现 | `waitForSelector` 10s 超时 |
| 9 | 非预期元素出现 | MutationObserver 检测 Error Boundary |
| 10 | 进程无响应 | WebDriver `evaluate()` 调用失败 |
| 11 | Tauri invoke 静默失败 | console.error 匹配 `"invoke failed"` |
| 12 | 降级产生错误结果 | 方向性断言失败 |

### 7.3 终止策略

| 级别 | 触发条件 | 行为 | 耗时 |
|------|---------|------|------|
| **HARD** | CRITICAL / 进程崩溃 / 连接断开 | Kill 测试 → Kill 应用 → 收集日志 → 生成报告 | <2s |
| **SOFT** | ERROR / TIMEOUT / ANOMALY | 完成当前步骤 → 跳过后续 → 截图现场 → 报告 | <5s |
| **CONTINUE** | WARN / 非致命 | 记录告警 → 继续执行 → 最终报告汇总 | 0 |

### 7.4 Playwright Fixture 注入

```typescript
// 每个测试自动获得 watchdog 实例
export const test = base.extend<{ watchdog: Watchdog; app: AppHelper }>({
  watchdog: async ({ page }, use) => {
    const watchdog = new Watchdog(page);
    const testTimeout = setTimeout(() => watchdog.forceTerminate({
      monitor: 'M3', level: 'TIMEOUT', message: 'Test exceeded 60s',
    }), 60_000);
    await watchdog.arm();
    await use(watchdog);
    await watchdog.disarm();
    clearTimeout(testTimeout);
  },
});
```

### 7.5 降级测试强制规则

每个测试用例必须至少包含 1 个降级检测断言。降级检测不足的测试在报告中标记为"⚠️ 低降级覆盖率"。

```typescript
// ✅ 合格: 操作断言 + 降级检测
test('调整曝光度', async ({ page, watchdog }) => {
  await page.fill('[data-testid="slider"]', '1.5');
  await expect(slider).toHaveValue('1.5');
  await watchdog.expectSliderUpdatesPreview(/*...*/);
  await watchdog.expectNoConsoleErrors();
});

// ❌ 不合格: 没有降级检测
test('调整曝光度', async ({ page }) => {
  await page.fill('[data-testid="slider"]', '1.5');
  await expect(slider).toHaveValue('1.5');
  // 缺少: 预览是否更新? console 有无错误?
});
```

### 7.6 错误报告结构

```
e2e-report/2026-07-25T14-30-00/
├── summary.json            # 汇总
├── index.html              # 可视化报告
├── watchdog.log            # Watchdog 全量日志
├── failures/
│   ├── test-name.json      # 失败上下文
│   ├── test-name.png       # 失败截图
│   ├── test-name.mp4       # 失败前 5s 录像
│   └── test-name.dom.html  # DOM 快照
├── degradations/
│   └── preview-not-updated.json
├── screenshots/
│   ├── step-001-*.png
│   └── ...
├── traces/
│   └── test-name.zip
└── logs/
    ├── console.log
    ├── tauri-backend.log
    └── driver.log
```

---

## 8. CI E2E Workflow

### 8.1 触发条件

```yaml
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

### 8.2 执行流程

1. 安装系统依赖（lcms2, libraw, libjxl, Tauri 2 依赖等）
2. Rust 工具链 + 缓存
3. Node.js + npm 缓存
4. 安装 Playwright chromium + tauri-driver
5. 构建 `cargo build --release -p imgcore-tui`
6. 启动 tauri-driver（后台）
7. 运行 `npm run test:e2e:ci`
8. 上传报告（总是执行，即使失败）

**超时限制：** 30 分钟

**门禁策略：** E2E 作为信息性检查（不 blocking PR 合并），但降级检测失败标记为 🔴 严重。

---

## 9. 版本管理

### 9.1 E2E 测试独立版本

```typescript
export const E2E_VERSION = {
  major: 0,           // 对应 imgcore v0
  minor: 1,           // 测试套件版本
  patch: 0,           // 修复调整
  totalTests: 22,
  totalAssertions: 308,
  degradationChecks: 133,
  compatibleApp: '>=0.1.0 <0.2.0',
};
```

### 9.2 版本一致性校验

Setup 阶段自动检查：
1. 构建时生成 `version.txt`（版本号 + commit + 构建时间）
2. 测试启动时读取 version.txt 对比
3. 版本不匹配 → 不运行测试 → 报错提示

### 9.3 测试数据版本

```
e2e/fixtures/
├── test-images/              # 通用测试图片（版本无关）
├── test-pipelines/v1/        # 管道模板 v1（随 schema 版本迭代）
└── test-schemas/v1/          # Schema fixture（随 backend 版本迭代）
```

---

## 10. 未解决问题

1. **tauri-driver 在 CI 中的稳定性：** 需要验证 `xdo` 工具是否在 GitHub Actions 中可用
2. **截图比对阈值：** M6 DOM 指纹算法需要确定碰撞避免策略
3. **跨平台：** 当前设计仅覆盖 Linux（ubuntu-latest），Windows/macOS 需后续补充
4. **前端组件测试覆盖率：** 当前 37 个单元测试，需要补充 FilmstripPanel、PipelineEditor 等关键组件的测试

---

## 11. 实施建议

**执行顺序：**

```
Phase 1 (P0):
  ├── M1: dev/check/test/clean 脚本 + Makefile.toml
  ├── M3: 前端 CI 接入 (ci-frontend.yml)
  └── E2E 框架: 22 个测试文件逐步实现

Phase 2 (P1):
  ├── M2: tracing 日志配置
  ├── M4: release 脚本 + CI release workflow
  └── M5: 组件测试补充 + proptest

Phase 3 (持续):
  ├── Watchdog 监控器逐步完善
  ├── 测试用例持续补充
  └── CI 稳定性调优
```
