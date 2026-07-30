# 环境搭建

本文档详细说明 imgcore 开发环境的搭建步骤，涵盖 Rust、Node.js、系统依赖、vcpkg 以及 Tauri 在各平台的配置。完成本文所有步骤后，应能运行 `cargo make dev` 启动完整的开发环境。

## 概述

imgcore 的技术栈横跨多个生态系统，开发环境依赖可归纳为以下几个层级：

```mermaid
graph TD
    A["操作系统层"] --> B["系统包管理器<br/>(apt/homebrew/vcpkg)"]
    B --> C["图像处理库<br/>(lcms2, libraw, libjxl, libheif, dav1d)"]
    B --> D["Tauri 运行时依赖<br/>(WebKitGTK, librsvg, AppIndicator)"]
    E["Rust 工具链"] --> F["cargo-make<br/>(任务调度)"]
    E --> G["Rust 编译器 + 组件<br/>(rustfmt, clippy, rust-src)"]
    H["Node.js 工具链"] --> I["npm 包<br/>(React, Vite, Playwright)"]
    J["Vcpkg"] --> C
    D --> K["Tauri 2 框架"]
    F & G & I & K --> L["cargo make dev<br/>开发模式"]
```

| 层级 | 技术 | 版本要求 |
|------|------|----------|
| Rust 工具链 | rustc + cargo | stable (1.75+) |
| Node.js 运行时 | Node + npm | 22 LTS |
| 系统包管理 | apt / homebrew / vcpkg | 视平台而定 |
| Tauri 框架 | tauri 2 | 2.x |
| 构建协调 | cargo-make | latest |

## Rust 工具链

### 安装 Rust

推荐使用 `rustup` 安装和管理 Rust 工具链：

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source "$HOME/.cargo/env"
```

验证安装：

```bash
rustc --version   # 应输出 stable 版本，如 rustc 1.85.0
cargo --version   # 应输出对应 cargo 版本
```

### 配置工具链

项目根目录的 `rust-toolchain.toml` 声明了所需组件：

```toml
# rust-toolchain.toml
[toolchain]
channel = "stable"
components = ["rustfmt", "clippy", "rust-src"]
```

`rust-src` 组件用于需要标准库源码的分析工具（如某些代码补全引擎和 sanitizer 构建）。若首次安装后提示缺失组件，可手动添加：

```bash
rustup component add rustfmt clippy rust-src
```

### 安装 cargo-make

`cargo-make` 是项目的统一任务调度工具，所有开发命令都通过它触发：

```bash
cargo install cargo-make
```

验证：

```bash
cargo make --version
```

`cargo-make` 读取项目根目录的 `Makefile.toml`，其中定义了 `dev`、`check`、`test`、`release` 等任务。后续章节会逐一详解。

## Node.js 环境

### 安装 Node.js

项目要求 Node.js 22 LTS。推荐使用 `nvm`（Node Version Manager）管理版本：

```bash
# 安装 nvm
curl -o- https://raw.githubusercontent.com/nvm-sh/nvm/v0.40.0/install.sh | bash
source "$HOME/.bashrc"

# 安装并使用 Node 22 LTS
nvm install 22
nvm use 22
```

验证：

```bash
node --version   # v22.x.x
npm --version    # 10.x.x
```

### 配置 npm

项目前端位于 `frontend/` 目录。首次克隆后需安装依赖：

```bash
cd frontend
npm ci
```

使用 `npm ci`（而非 `npm install`）以确保依赖版本与 `package-lock.json` 完全一致，避免 CI 环境与非 CI 环境的不一致。

### 前端工具链

前端技术栈包括：

| 工具 | 用途 | 版本 |
|------|------|------|
| React 19 | UI 框架 | ^19.0.0 |
| Vite 5 | 构建工具 / 开发服务器 | ^5.4.0 |
| TypeScript | 类型检查 | ^5.6.0 |
| Vitest | 单元测试 | ^4.1.10 |
| Playwright | E2E 测试 | ^1.62.0 |
| ESLint + Prettier | 代码质量 | 最新 |
| Fluent UI React | 组件库 | ^9.56.0 |
| Zustand | 状态管理 | ^5.0.0 |
| Immer | 不可变数据 | ^10.1.0 |
| @xyflow/react | DAG 编辑器 | ^12.0.0 |

全部依赖定义在 `frontend/package.json` 中。

## 系统依赖与 vcpkg

imgcore 依赖多个 C/C++ 图像处理库，需要通过系统包管理器或 vcpkg 安装。具体方式因操作系统而异。

```mermaid
flowchart LR
    subgraph Linux[Linux]
        apt["apt install<br/>lcms2-dev libraw-dev<br/>libjxl-dev libheif-dev<br/>libdav1d-dev"]
    end
    subgraph macOS[macOS]
        brew["brew install<br/>lcms2 libraw libjxl<br/>libheif dav1d"]
    end
    subgraph Windows[Windows]
        vcpkg["vcpkg install<br/>lcms2 libraw libjxl<br/>libheif dav1d"]
    end
    subgraph Rust[Rust 编译]
        crates["build.rs / Cargo.toml<br/>通过 pkg-config/vcpkg<br/>查找系统库"]
    end
    Linux --> crates
    macOS --> crates
    Windows --> vcpkg --> crates
```

### Linux (Ubuntu/Debian)

```bash
# 图像处理库
sudo apt-get update
sudo apt-get install -y \
  lcms2-dev \
  libraw-dev \
  libjxl-dev \
  libheif-dev \
  libdav1d-dev

# Tauri 2 运行时依赖
sudo apt-get install -y \
  libwebkit2gtk-4.1-dev \
  libxdo-dev \
  libssl-dev \
  libayatana-appindicator3-dev \
  librsvg2-dev \
  libxkbcommon-dev
```

各库用途：

| 包名 | 用途 |
|------|------|
| `lcms2-dev` | Little CMS 2 — 色彩管理引擎 |
| `libraw-dev` | LibRaw — RAW 格式解码 |
| `libjxl-dev` | JPEG XL 编解码 |
| `libheif-dev` | HEIF/HEIC 格式支持 |
| `libdav1d-dev` | AV1 解码器 |
| `libwebkit2gtk-4.1-dev` | Tauri WebView 渲染 |
| `libxdo-dev` | X11 自动化（E2E 测试用） |
| `libssl-dev` | TLS/SSL 加密 |
| `libayatana-appindicator3-dev` | 系统托盘图标 |
| `librsvg2-dev` | SVG 渲染 |
| `libxkbcommon-dev` | 键盘输入处理 |

### macOS

使用 Homebrew 安装：

```bash
# 图像处理库
brew install lcms2 libraw libjxl libheif dav1d
```

macOS 上 Tauri 2 依赖 WebKit 和 Cocoa，通过 Xcode Command Line Tools 提供：

```bash
xcode-select --install
```

macOS 无需额外的 Tauri 系统包（WebView 由 WKWebView 提供，绑定在系统框架中）。

### Windows

Windows 上使用 vcpkg 管理 C/C++ 依赖。项目根目录已包含 `vcpkg.json`：

```json
{
  "name": "imgcore",
  "version-string": "0.1.0",
  "dependencies": [
    "lcms2",
    "libraw",
    "libjxl",
    "libheif",
    "dav1d"
  ]
}
```

安装与配置步骤：

```bash
# 克隆 vcpkg（如未安装）
git clone https://github.com/Microsoft/vcpkg.git
cd vcpkg
bootstrap-vcpkg.bat
vcpkg integrate install

# 安装依赖（vcpkg.json 所在目录）
cd <project-root>
vcpkg install --triplet x64-windows-static-md
```

将 `VCPKG_ROOT` 环境变量指向 vcpkg 目录，确保 `Cargo.toml` 中的 `build.rs` 能正确找到库文件。

Windows 上 Tauri 2 需要 **WebView2**，这在 Windows 10 (1803+) 和 Windows 11 上已内置。若使用 Windows Server，需单独安装 Evergreen WebView2 运行时。

### 验证系统依赖

执行编译检查确认所有依赖就绪：

```bash
cargo check --workspace
```

若遇到链接错误，通常是某个 C 库未安装或 pkg-config 找不到。使用以下命令诊断：

```bash
# 检查 pkg-config 是否能找到库
pkg-config --cflags --libs lcms2   # 应输出 -I... -L... 路径
pkg-config --cflags --libs libraw   # 类似
```

## Tauri 2 环境

### 安装 Tauri CLI

```bash
cargo install tauri-cli --version "^2.0"
```

验证：

```bash
cargo tauri --version
```

### Tauri 项目配置

项目 Tauri 配置位于 `crates/imgcore-tui/tauri.conf.json`：

```json
{
  "$schema": "https://schema.tauri.app/config/2.0.0",
  "productName": "imgcore",
  "version": "0.1.0",
  "identifier": "dev.imgcore.app",
  "build": {
    "frontendDist": "../frontend/dist",
    "devUrl": "http://localhost:5173",
    "beforeDevCommand": "npm run dev",
    "beforeBuildCommand": "npm run build"
  },
  "app": {
    "windows": [{ "title": "imgcore" }],
    "security": { "csp": null }
  }
}
```

关键配置说明：

- **frontendDist** / **devUrl**：开发时 Vite 运行在 `localhost:5173`，Tauri 嵌入该 URL；生产时使用 `frontend/dist` 的静态文件。
- **beforeDevCommand** / **beforeBuildCommand**：Tauri 在启动前后自动执行的前端构建命令。
- **csp: null**：开发阶段关闭 CSP 限制；生产发布前应设置严格的安全策略。

## Platform-Specific Notes

### Linux 分发版差异

项目 CI 同时在 **ubuntu-22.04** 和 **ubuntu-24.04** 上运行。两者系统库版本略有差异，但上述 `apt` 包名一致。

如果使用其他 Linux 发行版（Fedora、Arch、openSUSE），需查找等效包名：

| Ubuntu 包名 | Fedora 等效 | Arch 等效 |
|-------------|-------------|-----------|
| `lcms2-dev` | `lcms2-devel` | `lcms2` |
| `libraw-dev` | `libraw-devel` | `libraw` |
| `libjxl-dev` | `libjxl-devel` | `libjxl` |
| `libheif-dev` | `libheif-devel` | `libheif` |
| `libdav1d-dev` | `dav1d-devel` | `dav1d` |
| `libwebkit2gtk-4.1-dev` | `webkit2gtk4.1-devel` | `webkit2gtk-4.1` |
| `libayatana-appindicator3-dev` | `libayatana-appindicator-devel` | `libayatana-appindicator` |

### Windows MSVC 工具链

Windows 上 Rust 默认使用 MSVC 工具链，与 vcpkg 的 `x64-windows-static-md` 三元组完全兼容。确保：

1. 安装 Visual Studio 2022 Build Tools（或完整 VS），勾选 "C++ 生成工具" 工作负载。
2. 设置环境变量：
   ```powershell
   $env:VCPKG_ROOT = "C:\path\to\vcpkg"
   $env:Path = "$env:VCPKG_ROOT;$env:Path"
   ```
3. vcpkg 使用动态 CRT（`/MD`），与 Rust 的 MSVC ABI 兼容。

### macOS Apple Silicon (ARM)

在 M1/M2/M3 Mac 上，brew 安装的库位于 `/opt/homebrew/lib` 和 `/opt/homebrew/include`。Rust 的 pkg-config 会自动识别，无需额外配置。

如果遇到链接错误，检查 `PKG_CONFIG_PATH`：

```bash
export PKG_CONFIG_PATH="/opt/homebrew/lib/pkgconfig:$PKG_CONFIG_PATH"
```

## 开发工具推荐

以下工具非必需，但能显著提升开发效率：

| 工具 | 用途 | 安装方式 |
|------|------|----------|
| `cargo-watch` | 文件变更自动重编译 | `cargo install cargo-watch` |
| `cargo-llvm-cov` | 代码覆盖率 | `cargo install cargo-llvm-cov` |
| `cargo-fuzz` | 模糊测试 | `cargo install cargo-fuzz` |
| `tauri-driver` | E2E 测试驱动 | `cargo install tauri-driver` |
| `bat` | 带语法高亮的 cat | `cargo install bat` |
| `fd-find` | 更快的 find | `cargo install fd-find` |
| `ripgrep` | 更快的 grep | `cargo install ripgrep` |
| `direnv` | 自动加载环境变量 | 系统包管理器 |

## 环境验证脚本

完成所有安装后，运行以下命令验证环境就绪：

```bash
# 验证 Rust 工具链
rustc --version
cargo --version
rustup component list --installed

# 验证 cargo-make
cargo make --version

# 验证 Node.js
node --version
npm --version

# 编译检查（不生成二进制，仅检查类型和依赖）
cargo check --workspace

# 前端依赖安装
cd frontend && npm ci && cd ..

# 全量检查（包含格式化、lint、测试、构建）
cargo make check
```

如果 `cargo make check` 全部通过，开发环境即完全就绪。

## 常见问题

### 编译错误：找不到 lcms2.h

```text
error: failed to run custom build command for 'lcms2-sys v...'
  --- stderr
  ../../lcms2-sys/lcms2.h: No such file or directory
```

解决：安装 `lcms2-dev`（Linux）或 `brew install lcms2`（macOS），或通过 vcpkg 安装（Windows）。

### Tauri 构建失败：WebKitGTK 未找到

```text
The system library 'webkit2gtk-4.1' is not installed
```

解决：安装 `libwebkit2gtk-4.1-dev`（Linux）。macOS 和 Windows 无需此步骤。

### 前端启动失败：端口被占用

```text
Error: listen EADDRINUSE :::5173
```

解决：Vite 开发服务器默认端口 5173。可修改 `frontend/vite.config.ts` 中的 `server.port`，或终止占用进程：

```bash
lsof -ti:5173 | xargs kill -9
```

### npm ci 失败：锁文件版本不匹配

```text
npm ERR! cipm can only install packages when your package.json and package-lock.json
or npm-shrinkwrap.json are in sync.
```

解决：运行 `npm install` 重新生成 `package-lock.json`，并提交变更。

## 下一步

环境搭建完成后，请阅读：

- [脚本体系](./scripts) — 了解 dev/check/test/clean/release 等开发命令
- [开发工作流](./workflow) — 每日开发循环与分支策略
- [CI/CD 管道](./ci-cd) — 持续集成与部署配置
