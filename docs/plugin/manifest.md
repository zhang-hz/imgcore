# 插件清单与打包

> [!WARNING]
> **实现现状标注（审计 F22，2026-08-02）**：本文档描述的是**设计规格**中的
> `plugin.toml` 清单格式，与当前代码实现**不一致**。现状：
> - `crates/imgcore-plugin` 实现读取的是 **`manifest.json`**（serde_json 解析，
>   见 `loader.rs` 的 `plugin_dir.join("manifest.json")` 与 `manifest.rs` 的
>   `PluginManifest::from_json`），文件格式为 JSON 而非 TOML。
> - 插件子系统**未在生产中接线**：`main.rs` 的 `invoke_handler` 未加载
>   `imgcore-plugin`，前端 `operators.` 命令消费的是内置 `OpRegistry`
>   （imgcore-ops-builtin），动态插件加载/权限模型（dlopen、permissions 检查）
>   尚无调用点。
> 下文 `plugin.toml` 的字段语义仍可作为设计参考，但以
> `crates/imgcore-plugin/src/manifest.rs`（JSON 结构）为权威实现。

## 概述

每个 imgcore 插件通过一个清单文件描述自身信息、ABI 兼容性和权限需求。插件打包为一个目录，包含编译好的动态链接库和清单文件，放置在指定的插件搜索路径下即可被 imgcore 自动发现和加载。

本文将详细介绍清单文件的格式规范、插件目录结构、打包分发流程和安装路径约定。

---

## plugin.toml 清单文件

### 文件位置

`plugin.toml` 必须放置在插件目录的根路径下，与 `.so` / `.dll` 文件同级。

```
~/.config/imgcore/plugins/vignette/
├── plugin.toml          # ← 必须
├── libimgcore_vignette.so
└── assets/              # 可选：附属资源
```

### 顶层结构

```toml
[plugin]       # 插件元信息（必需）
[abi]          # ABI 版本协商（必需）
[permissions]  # 权限声明（必需）
[install]      # 安装配置（可选）
[dependencies] # 依赖声明（可选）
[metadata]     # 厂商元数据（可选）
```

---

## `[plugin]` 节：插件元信息

### 字段清单

```toml
[plugin]
name = "vignette"
version = "0.1.0"
author = "Your Name"
email = "your@email.com"
description = "暗角 (Vignette) 图像效果——使图像边缘变暗，突出中心主体"
license = "MIT"
homepage = "https://github.com/yourname/imgcore-vignette"
repository = "https://github.com/yourname/imgcore-vignette"
documentation = "https://docs.imgcore.dev/plugins/vignette"
icon = "assets/icon.png"
category = "Filter"
tags = ["暗角", "vignette", "暗影", "边缘"]
```

### 字段说明

| 字段 | 类型 | 必须 | 说明 |
|------|------|------|------|
| `name` | string | 是 | 插件标识符（小写字母、数字、下划线、连字符，长度 2-64 字符） |
| `version` | string | 是 | 语义化版本号（遵循 SemVer 2.0） |
| `author` | string | 是 | 作者姓名或组织名称 |
| `email` | string | 否 | 联系邮箱 |
| `description` | string | 否 | 简短描述（≤ 200 字符，作为前端显示文案） |
| `license` | string | 否 | SPDX 许可证标识符（如 `"MIT"`, `"GPL-3.0"`, `"Apache-2.0"`） |
| `homepage` | string | 否 | 项目主页 URL |
| `repository` | string | 否 | 源码仓库 URL |
| `documentation` | string | 否 | 文档 URL |
| `icon` | string | 否 | 图标文件路径（相对于插件目录，推荐 64x64 PNG） |
| `category` | string | 否 | 算子默认分类（可被实际注册的算子覆盖） |
| `tags` | string[] | 否 | 搜索标签 |

### 命名规则

`name` 字段必须满足：

- 只含小写字母（`a-z`）、数字（`0-9`）、下划线（`_`）、连字符（`-`）
- 长度在 2 到 64 个字符之间
- 不能以连字符开头或结尾
- 不能与已有插件重名

合法的名称示例：`vignette`、`hue_shift`、`noise-reduction-v2`、`my_plugin_2024`

### 版本号规则

版本号遵循 SemVer 2.0 规范：`MAJOR.MINOR.PATCH`

- `MAJOR` 不兼容的 API 变更
- `MINOR` 向后兼容的功能新增
- `PATCH` 向后兼容的缺陷修复

版本号用于 `[abi]` 节的版本协商以及用户界面中的信息展示。

---

## `[abi]` 节：ABI 版本协商

### 字段清单

```toml
[abi]
min_version = 1
max_version = 2
```

### 字段说明

| 字段 | 类型 | 必须 | 说明 |
|------|------|------|------|
| `min_version` | integer | 是 | 插件支持的最低宿主 ABI 版本 |
| `max_version` | integer | 是 | 插件支持的最高宿主 ABI 版本 |

### 协商算法

```mermaid
flowchart TD
    A[读取宿主 ABI 版本 H] --> B{min_version ≤ H ≤ max_version?}
    B -->|是| C[加载插件]
    B -->|否| D{ H < min_version ?}
    D -->|是| E[拒绝: 插件需要更新的宿主]
    D -->|否| F[拒绝: 宿主的 ABI 版本已过新]
    C --> G[使用宿主版本 H 的 ABI]

    style C fill:#90EE90
    style E fill:#FFB6C6
    style F fill:#FFB6C6
```

### 版本演进策略

| 宿主 ABI 版本 | 变更内容 |
|---------------|---------|
| 1 | 初始版本 |
| 2 | 新增 `read_file` 和 `get_image_info` 宿主 API |
| 3 | 计划中：新增异步宿主 API |

插件开发者应：

1. 针对最新的稳定 ABI 版本开发
2. 声明尽可能窄的范围（如 `[1, 2]`），避免与未测试过的宿主版本配对
3. 使用 `min_version` 确保宿主提供插件所需的所有 API 功能

---

## `[permissions]` 节：权限声明

### 字段清单

```toml
[permissions]
allow_fs_read = false
allow_fs_write = false
allow_network = false
allow_process = false
allow_env_read = false
allow_alloc_large = false
allow_raw_syscall = false
```

### 权限字段说明

| 字段 | 类型 | 默认值 | 说明 |
|------|------|--------|------|
| `allow_fs_read` | boolean | `false` | 允许通过宿主 API 读取文件系统 |
| `allow_fs_write` | boolean | `false` | 允许通过宿主 API 写入文件系统 |
| `allow_network` | boolean | `false` | 允许网络访问（目前未实现检查） |
| `allow_process` | boolean | `false` | 允许创建子进程 |
| `allow_env_read` | boolean | `false` | 允许读取环境变量 |
| `allow_alloc_large` | boolean | `false` | 允许单次分配超过 100MB 内存 |
| `allow_raw_syscall` | boolean | `false` | 允许直接系统调用（极度危险） |

### 权限检查机制

```mermaid
sequenceDiagram
    participant Plugin as 插件代码
    participant HostAPI as 宿主 API
    participant PermEngine as 权限引擎
    participant Audit as 审计日志

    Plugin->>HostAPI: 调用 fs_read(path)
    HostAPI->>PermEngine: check(FsRead)
    PermEngine->>PermEngine: 读取插件权限位

    alt 权限允许
        PermEngine-->>HostAPI: Ok
        HostAPI->>HostAPI: 执行文件读取
        HostAPI-->>Plugin: 返回数据
        HostAPI->>Audit: log("vignette: fs_read /path/to/file")
    else 权限拒绝
        PermEngine-->>HostAPI: Err(PermissionDenied)
        HostAPI-->>Plugin: Err("PermissionDenied: FsRead")
        HostAPI->>Audit: log("vignette: PERMISSION_DENIED fs_read")
    end
```

### 最小权限原则

只声明插件真正需要的权限：

```toml
# 暗角插件：不需要任何外部资源访问
[permissions]
allow_fs_read = false
allow_fs_write = false
allow_network = false
allow_process = false
allow_alloc_large = true   # 处理大图像时需要大内存
```

```toml
# 文件输出插件：需要写入权限
[permissions]
allow_fs_read = false
allow_fs_write = true     # 需要写输出文件
allow_network = false
allow_process = false
allow_alloc_large = true
```

```toml
# 需要读取镜头校正数据库的插件
[permissions]
allow_fs_read = true      # 需要读取 lensfun 数据库
allow_fs_write = false
allow_network = false
allow_process = false
allow_alloc_large = false
```

### 权限升级流程

如果插件在运行时尝试执行未被允许的操作，宿主 API 返回 `PluginError::PermissionDenied`：

```rust
// 宿主 API 的实现
impl HostApiV1 for PluginHost {
    fn read_file(&self, path: &Path) -> Result<Vec<u8>, PluginError> {
        self.permissions.check(PermissionFlag::FsRead)?;
        // 执行读操作...
    }
}
```

用户可以在 imgcore 的设置界面中修改已安装插件的权限设置。

---

## `[install]` 节：安装配置

### 字段清单

```toml
[install]
target_platform = "any"
min_imgcore_version = "0.1.0"
max_imgcore_version = "1.0.0"
install_size_kb = 128
```

### 字段说明

| 字段 | 类型 | 必须 | 说明 |
|------|------|------|------|
| `target_platform` | string | 否 | 目标平台：`"any"` / `"linux"` / `"windows"` / `"macos"` |
| `min_imgcore_version` | string | 否 | 所需的最低 imgcore 版本 |
| `max_imgcore_version` | string | 否 | 兼容的最高 imgcore 版本 |
| `install_size_kb` | integer | 否 | 安装大小估计（用于安装前提示） |

---

## `[dependencies]` 节：依赖声明

### 字段清单

```toml
[dependencies]
imgcore_version = ">=0.1.0"
plugins = ["lensfun-database >=1.0"]
```

| 字段 | 类型 | 说明 |
|------|------|------|
| `imgcore_version` | string | 所需的 imgcore 版本范围（SemVer 范围表达式） |
| `plugins` | string[] | 依赖的其他插件（格式：`"name version_range"`） |

### 版本范围语法

| 表达式 | 含义 |
|--------|------|
| `">=1.0.0"` | 大于等于 1.0.0 |
| `">=0.1.0, <1.0.0"` | 大于等于 0.1.0 且小于 1.0.0 |
| `"0.x"` | 0.x 系列任意版本 |
| `"*"` | 任意版本 |
| `"0.1.0"` | 精确匹配 |

---

## `[metadata]` 节：厂商元数据

### 字段清单

```toml
[metadata]
vendor = "Your Company"
build_tool = "cargo"
build_version = "1.75.0"
build_timestamp = "2026-07-19T12:00:00Z"
signature = "..."  # 数字签名（预留）
```

此节内容仅用于信息展示和审计，不影响插件加载行为。

---

## 完整 plugin.toml 示例

下面是一个生产级别的完整清单文件：

```toml
[plugin]
name = "vignette"
version = "0.2.0"
author = "Jane Developer"
email = "jane@example.com"
description = "可自定义形状和颜色的专业暗角效果算子"
license = "MIT"
homepage = "https://github.com/jane/imgcore-vignette"
repository = "https://github.com/jane/imgcore-vignette"
icon = "icon.png"
category = "Filter"
tags = ["暗角", "vignette", "镜头", "暗影", "效果"]

[abi]
min_version = 1
max_version = 2

[permissions]
allow_fs_read = false
allow_fs_write = false
allow_network = false
allow_process = false
allow_alloc_large = true
allow_env_read = false
allow_raw_syscall = false

[install]
target_platform = "any"
min_imgcore_version = "0.1.0"
max_imgcore_version = "1.0.0"
install_size_kb = 256

[dependencies]
imgcore_version = ">=0.1.0"

[metadata]
vendor = "Jane's Photo Tools"
build_tool = "cargo 1.78"
build_timestamp = "2026-07-25T10:30:00Z"
```

---

## 插件目录结构

### 标准结构

```
{plugin_dir}/
├── plugin.toml              # 清单文件（必须）
├── lib{name}.so             # Linux 动态库（必须，根据平台选择）
├── {name}.dll               # Windows 动态库（必须，根据平台选择）
├── icon.png                 # 插件图标（推荐，64x64 PNG）
├── assets/                  # 附属资源（可选）
│   ├── presets/             # 预设文件
│   │   └── soft_vignette.json
│   ├── shaders/             # GPU 着色器（可选）
│   │   └── vignette.wgsl
│   └── locale/              # 本地化文件（可选）
│       ├── zh-CN.toml
│       └── ja.toml
├── README.md                # 说明文档（可选）
└── LICENSE                  # 许可证文件（可选）
```

### 多平台插件目录

推荐在同一个插件目录中放置多个平台的动态库，imgcore 在加载时自动选择当前平台的库文件：

```
~/.config/imgcore/plugins/vignette/
├── plugin.toml
├── libimgcore_vignette.so       # Linux x86_64
├── libimgcore_vignette_aarch64.so  # Linux ARM64
├── imgcore_vignette.dll         # Windows x86_64
├── icon.png
└── README.md
```

### 资源引用

清单文件中引用的资源路径（如 `icon`）是相对于插件目录的相对路径：

```toml
[plugin]
icon = "assets/icon.png"
# 对应文件: {plugin_dir}/assets/icon.png
```

---

## 打包与分发

### 打包格式

插件以 `.imgcore-plugin` 为扩展名的 ZIP 格式压缩包进行分发：

```
vignette-0.2.0.imgcore-plugin  ← ZIP 文件
```

### 压缩包内容

```
vignette-0.2.0.imgcore-plugin/
├── plugin.toml
├── libimgcore_vignette.so
├── libimgcore_vignette_aarch64.so
├── imgcore_vignette.dll
├── icon.png
├── assets/
│   └── presets/
│       └── soft_vignette.json
└── README.md
```

### 构建打包脚本

创建一个 `package.sh` 脚本来自动化打包过程：

```bash
#!/bin/bash
# package.sh — 构建并打包插件

set -euo pipefail

NAME="vignette"
VERSION=$(grep '^version' Cargo.toml | head -1 | cut -d'"' -f2)
PACKAGE_NAME="${NAME}-${VERSION}.imgcore-plugin"

echo "==> 构建 Linux 版本"
cargo build --release --target x86_64-unknown-linux-gnu

echo "==> 构建 Windows 版本（交叉编译）"
cargo build --release --target x86_64-pc-windows-gnu

echo "==> 创建打包目录"
PACKAGE_DIR="${NAME}-${VERSION}"
mkdir -p "${PACKAGE_DIR}/assets/presets"

echo "==> 复制文件"
cp plugin.toml "${PACKAGE_DIR}/"
cp target/x86_64-unknown-linux-gnu/release/lib${NAME}.so \
   "${PACKAGE_DIR}/lib${NAME}.so"
cp target/x86_64-pc-windows-gnu/release/${NAME}.dll \
   "${PACKAGE_DIR}/${NAME}.dll"
cp icon.png "${PACKAGE_DIR}/" 2>/dev/null || true
cp README.md "${PACKAGE_DIR}/" 2>/dev/null || true

echo "==> 创建 ZIP 包"
cd "${PACKAGE_DIR}"
zip -r "../${PACKAGE_NAME}" .
cd ..

echo "==> 清理"
rm -rf "${PACKAGE_DIR}"

echo "打包完成: ${PACKAGE_NAME}"
```

### 包验证

打包完成后，使用 `imgcore plugin verify` 命令验证包的有效性：

```bash
# 验证插件包
imgcore plugin verify vignette-0.2.0.imgcore-plugin

# 输出示例:
# ✓ plugin.toml 格式正确
# ✓ ABI 版本 [1, 2] 兼容宿主 v2
# ✓ 包含 Linux 动态库 (libvignette.so)
# ✓ 资源文件: icon.png 存在
# ✓ 无已知兼容性问题
```

### 分发选项

| 方式 | 说明 | 适用场景 |
|------|------|---------|
| 手动安装 | 用户解压到插件目录 | 开发测试 |
| imgcore 插件管理器 | 通过内置浏览器下载安装 | 正式分发 |
| Git 仓库 | 用户 git clone 后自行编译 | 开源插件 |
| 包管理器 | 通过系统包管理器安装 | 发行版集成 |

---

## 安装路径

### 默认搜索路径

插件搜索优先级从高到低排列：

```mermaid
flowchart TD
    A[插件加载] --> B[检查 IMGORE_PLUGIN_PATH 环境变量]
    B -->|设置| C[扫描该路径]
    B -->|未设置| D[扫描默认路径]

    D --> E1["~/.config/imgcore/plugins/ (Linux 用户级)"]
    D --> E2["/usr/local/lib/imgcore/plugins/ (Linux 系统级)"]
    D --> E3["%APPDATA%/imgcore/plugins/ (Windows 用户级)"]
    D --> E4["{app_dir}/plugins/ (应用捆绑)"]

    C --> F[合并所有发现的插件]
    E1 --> F
    E2 --> F
    E3 --> F
    E4 --> F

    F --> G[按优先级排序, 同名插件高优先级覆盖低优先级]
```

### 各平台默认路径

| 平台 | 路径类型 | 路径 |
|------|---------|------|
| Linux | 用户级 | `~/.config/imgcore/plugins/` |
| Linux | 系统级 | `/usr/local/lib/imgcore/plugins/` |
| Linux | 应用捆绑 | `{app_dir}/plugins/`（如 `/opt/imgcore/plugins/`） |
| Windows | 用户级 | `%APPDATA%\imgcore\plugins\`（通常为 `C:\Users\{用户名}\AppData\Roaming\imgcore\plugins\`） |
| Windows | 应用捆绑 | `{app_dir}\plugins\` |
| 通用 | 环境变量 | `$IMGORE_PLUGIN_PATH`（可指定多个路径，用 `:` 分隔） |

### 同名插件优先级

当多个搜索路径中存在同名插件（`name` 字段相同）时：

1. 高优先级路径中的插件覆盖低优先级路径中的同名插件
2. 同一路径内，后找到的覆盖先找到的（按字母序）
3. 覆盖时不会加载被覆盖的插件——只有优先级最高的版本被加载

### 手动安装示例

```bash
# Linux 用户级安装
mkdir -p ~/.config/imgcore/plugins/vignette
cp libimgcore_vignette.so ~/.config/imgcore/plugins/vignette/
cp plugin.toml ~/.config/imgcore/plugins/vignette/
cp icon.png ~/.config/imgcore/plugins/vignette/

# 验证安装
imgcore plugin list
# 应看到: vignette 0.2.0 [loaded]
```

```powershell
# Windows 用户级安装
mkdir -Force "$env:APPDATA\imgcore\plugins\vignette"
Copy-Item imgcore_vignette.dll "$env:APPDATA\imgcore\plugins\vignette\"
Copy-Item plugin.toml "$env:APPDATA\imgcore\plugins\vignette\"
Copy-Item icon.png "$env:APPDATA\imgcore\plugins\vignette\"
```

### 使用插件管理器安装

```bash
# 从本地文件安装
imgcore plugin install ./vignette-0.2.0.imgcore-plugin

# 从 URL 安装
imgcore plugin install https://plugins.imgcore.dev/vignette-0.2.0.imgcore-plugin

# 列出已安装插件
imgcore plugin list

# 卸载插件
imgcore plugin uninstall vignette

# 启用/禁用
imgcore plugin disable vignette
imgcore plugin enable vignette
```

---

## 开发调试工作流

### 开发目录结构

推荐在开发时使用符号链接，避免每次编译后手动复制：

```bash
# 创建符号链接指向开发目录
ln -s /home/me/projects/imgcore-vignette ~/.config/imgcore/plugins/vignette-dev

# 开发目录结构:
# imgcore-vignette/
# ├── Cargo.toml
# ├── plugin.toml
# ├── src/
# │   └── lib.rs
# └── target/
#     └── release/
#         └── libimgcore_vignette.so
```

### 开发时快速迭代

```bash
# 1. 编译
cargo build --release

# 2. 复制到插件目录
cp target/release/libimgcore_vignette.so ~/.config/imgcore/plugins/vignette/

# 3. 检查日志确认加载
tail -f ~/.local/share/imgcore/logs/imgcore.log
# [INFO] 热重载: vignette 版本 0.2.0 已加载

# 4. 或者使用一键脚本
cat > build-and-install.sh << 'EOF'
#!/bin/bash
cargo build --release && \
cp target/release/libimgcore_vignette.so ~/.config/imgcore/plugins/vignette/ && \
echo "已安装，触发热重载"
EOF
chmod +x build-and-install.sh
./build-and-install.sh
```

### 调试日志

```bash
# 启用插件的详细日志
export IMGORE_LOG=plugin=trace

# 启动 imgcore
imgcore

# 日志输出示例:
# [TRACE plugin::loader] 扫描目录: ~/.config/imgcore/plugins/vignette
# [DEBUG plugin::loader] 解析 plugin.toml: vignette 0.2.0
# [INFO  plugin::loader] ABI 握手: 插件 [1,2] × 宿主 2 → ✓
# [DEBUG plugin::loader] dlopen: libimgcore_vignette.so
# [DEBUG plugin::loader] 解析符号: imgcore_register_nodes
# [INFO  plugin::registry] 注册算子: vignette (暗角效果)
# [INFO  plugin::loader] 插件 vignette v0.2.0 加载完成
```

---

## 常见问题

### Q: `plugin.toml` 解析失败

```
[ERROR] plugin::manifest: 解析 plugin.toml 失败: TOML parse error at line 3
```

可能的原因：
- `[plugin]` 节标题拼写错误（注意是 `[plugin]` 不是 `[plugins]`）
- 字段值类型不匹配（如 `version` 应为字符串而不是数字）
- 使用了 TAB 缩进（TOML 不支持 TAB，请使用空格）

### Q: 插件无法被发现

```
[DEBUG] plugin::loader: 扫描目录 ~/.config/imgcore/plugins/vignette
[WARN]  plugin::loader: 缺少 plugin.toml，跳过
```

确认：
1. `plugin.toml` 文件确实存在于该目录下
2. 文件名大小写正确（Linux 上区分大小写）
3. 文件扩展名为 `.toml` 而非 `.toml.bak`

### Q: ABI 版本不匹配

```
[ERROR] plugin::loader: vignette: ABI 版本不匹配: 插件需要 [3, 4]，宿主版本 2
```

升级你的插件以支持更低的 ABI 版本，或者升级你的 imgcore 版本以匹配插件要求。

### Q: 权限被拒绝

```
[ERROR] vignette::process: PermissionDenied: FsRead
```

在 `plugin.toml` 中添加所需的权限声明，然后重新加载插件。

### Q: 热重载没有生效

- 确认文件系统事件被正确触发：某些编辑器（如 vim）的写文件策略可能不会触发 `inotify`
- 检查防抖动窗口（默认 500ms）：短时间内的多次变更会被合并
- 日志级别设置为 `debug` 或 `trace` 以查看更多信息

---

## 最佳实践总结

| 实践 | 说明 |
|------|------|
| **始终提供 `plugin.toml`** | 没有清单文件的共享库不会被加载 |
| **精确声明 ABI 范围** | 只声明你测试过的 ABI 版本范围 |
| **最小权限** | 只声明插件真正需要的权限 |
| **包含图标** | 64x64 PNG 图标提升用户体验 |
| **遵循 SemVer** | 版本号反映 API 兼容性 |
| **打包多平台** | 在压缩包中包含多个平台的动态库 |
| **使用符号链接** | 开发时符号链接到插件目录，简化迭代 |
| **包含 README** | 帮助用户了解插件的功能和使用方法 |
| **验证包完整性** | 发布前使用 `imgcore plugin verify` 检查 |
