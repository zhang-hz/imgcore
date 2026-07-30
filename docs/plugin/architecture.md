# 插件架构

## 概述

imgcore 的插件系统允许第三方开发者通过动态链接库（.so / .dll）扩展图像处理算子，无需修改核心代码即可为平台添加新的滤镜、调整工具或集成第三方处理库。整个插件系统围绕四个核心设计目标构建：

| 目标 | 说明 |
|------|------|
| **安全隔离** | 插件在宿主进程内运行，通过权限模型和 ABI 契约限制其行为范围 |
| **动态发现** | 启动时自动扫描插件目录，运行时可选热加载 |
| **版本协商** | 插件与宿主之间的 ABI 版本通过握手协议兼容，避免加载不匹配的二进制 |
| **声明式参数** | 插件通过 JSON Schema 声明其参数，前端自动生成 UI 控件 |

本文档从全局视角描述插件系统的架构设计，涵盖发现机制、动态加载、沙箱模型和生命周期管理四个核心主题。

---

## 系统分层

插件系统在 imgcore 整体架构中处于中间层，连接核心运行时与外部扩展。

```mermaid
flowchart TB
    subgraph Host [宿主进程]
        A[imgcore-core] --> B[imgcore-plugin]
        B --> C[dlopen / LoadLibrary]
        B --> D[PluginRegistry]
        B --> E[PermissionEngine]
        B --> F[WatchDog / HotReload]
    end

    subgraph Plugin [插件沙箱]
        G[libfoo.so] --> H[extern \"C\" ABI]
        H --> I[HostApiV1 回调]
    end

    subgraph Frontend [前端]
        J[React UI] --> K[Tauri invoke]
        K --> L[Backend Commands]
        L --> B
    end

    C <--> H
    F --> G
    D --> I
```

### 各层职责

| 层 | Crate | 职责 |
|----|-------|------|
| **核心层** | `imgcore-core` | 图像数据结构、DAG 引擎、算子 SDK |
| **插件运行时** | `imgcore-plugin` | 动态加载、ABI 协商、生命周期管理、权限控制 |
| **宿主 API** | `imgcore-plugin::host_api` | 插件可调用的宿主服务（内存分配、日志、图像查询） |
| **沙箱边界** | `imgcore-plugin::permissions` | 权限声明与运行时检查 |

---

## 插件发现机制

插件发现分为**静态注册**和**动态扫描**两条路径。

```mermaid
flowchart LR
    Start[应用启动] --> Scan[扫描插件目录]
    Scan --> Parse[解析 plugin.toml]
    Parse --> CheckABI[ABI 版本握手]
    CheckABI --> Pass{通过?}

    Pass -->|是| Load[dlopen 加载]
    Pass -->|否| Skip[跳过并记录日志]

    Load --> Init[调用 init]
    Init --> Register[注册算子到 Registry]
    Register --> Ready[插件就绪]

    subgraph Runtime [运行中]
        Watch[目录监视] -->|文件变更| Reload[热重载]
        Reload --> Parse
    end
```

### 扫描路径

插件搜索路径按优先级排列：

| 优先级 | 路径 | 平台 | 说明 |
|--------|------|------|------|
| 1 | `~/.config/imgcore/plugins/` | Linux | 用户级插件 |
| 2 | `/usr/local/lib/imgcore/plugins/` | Linux | 系统级插件 |
| 3 | `%APPDATA%/imgcore/plugins/` | Windows | 用户级插件 |
| 4 | `{app_dir}/plugins/` | 通用 | 应用捆绑插件 |
| 5 | `IMGORE_PLUGIN_PATH` 环境变量 | 通用 | 开发调试用 |

扫描时，插件运行时会遍历每个目录中的子目录（一个插件一个目录），查找 `plugin.toml` 清单文件。如果目录中包含 `.so` 或 `.dll` 文件但缺少 `plugin.toml`，该目录将被忽略并记录警告。

### 清单解析

每个插件目录必须包含一个 `plugin.toml` 文件，其格式如下：

```toml
[plugin]
name = "vignette"
version = "0.1.0"
author = "Your Name"
description = "A vignette (暗角) 效果算子"
license = "MIT"

[abi]
min_version = 1
max_version = 2

[permissions]
allow_fs_read = false
allow_fs_write = false
allow_network = false
allow_process = false
```

清单解析器在发现阶段仅做语法校验和字段提取，不执行任何 I/O 操作。所有字段必须在启动前验证完毕。

### ABI 版本协商

插件必须声明其兼容的 ABI 版本范围。宿主在加载时执行以下握手协议：

```
宿主版本 H  = 2
插件范围   = [min_version=1, max_version=2]

协商结果:
  H ∈ [min, max] → 加载, 使用宿主版本 H 的 ABI
  H < min       → 拒绝: 插件需要更新的宿主
  H > max       → 拒绝: 宿主的 ABI 版本已过新
```

この协商通过调用插件的 `imgcore_plugin_abi_version()` 符号完成。宿主在 `dlopen` 后立即调用此函数，无需先解析其他符号。

```c
// 插件必须导出的 ABI 版本函数
uint32_t imgcore_plugin_abi_version(void) {
    return 2;  // 该插件支持 ABI v2
}
```

---

## 动态加载

动态加载是插件系统的核心机制，基于操作系统标准的动态链接能力。

### 加载流程

```mermaid
sequenceDiagram
    participant Host as 宿主
    participant Loader as Loader
    participant Lib as 共享库
    participant Registry as 算子注册表

    Host->>Loader: load_plugin(path)
    Loader->>Lib: dlopen(path)
    Lib-->>Loader: handle

    Loader->>Lib: dlsym(abi_version)
    Lib-->>Loader: 返回版本号
    Loader->>Loader: 版本协商

    alt 版本通过
        Loader->>Lib: dlsym(register_nodes)
        Lib-->>Loader: 函数指针
        Loader->>Lib: 调用 register_nodes(host, register_cb, ctx)
        Lib->>Registry: register(descriptor)
        Registry-->>Loader: ok

        Loader->>Lib: dlsym(init)
        alt init 存在
            Loader->>Lib: 调用 init()
            Lib-->>Loader: Status::Ok
        end

        Loader-->>Host: PluginInstance
    else 版本不通过
        Loader-->>Host: Error::AbiMismatch
        Loader->>Lib: dlclose(handle)
    end
```

### 加载器实现

加载器 `PluginLoader` 封装了平台特定的动态链接操作：

| 平台 | 加载函数 | 扩展名 | 符号查找 |
|------|---------|--------|---------|
| Linux | `libc::dlopen` | `.so` | `libc::dlsym` |
| Windows | `win32::LoadLibraryW` | `.dll` | `win32::GetProcAddress` |

核心代码如下（简化示意）：

```rust
// imgcore-plugin/src/loader.rs
impl PluginLoader {
    pub fn load(path: &Path, manifest: &PluginManifest) -> Result<PluginInstance, PluginError> {
        // 1. ABI 版本握手
        let abi = manifest.abi_version();
        if !self.abi_compatible(abi) {
            return Err(PluginError::AbiMismatch {
                expected: self.host_abi_version(),
                got: abi,
            });
        }

        // 2. 打开共享库
        let lib = unsafe { Library::new(path) }
            .map_err(|e| PluginError::LoadFailed(path.to_owned(), e.to_string()))?;

        // 3. 解析 register_nodes 符号
        let register_fn: RegisterNodesFn = unsafe {
            lib.get(b"imgcore_register_nodes\0")
        }.map_err(|_| PluginError::MissingSymbol("imgcore_register_nodes".into()))?;

        // 4. 注册算子
        let mut descriptors = Vec::new();
        let register_cb = |desc: PluginNodeDescriptor| {
            descriptors.push(desc);
        };
        register_fn(&self.host_api, &register_cb, std::ptr::null_mut());

        // 5. 调用可选的 init
        if let Ok(init_fn) = unsafe { lib.get::<fn() -> i32>(b"imgcore_plugin_init\0") } {
            let status = init_fn();
            if status != 0 {
                return Err(PluginError::InitFailed(status));
            }
        }

        Ok(PluginInstance {
            lib: Some(lib),
            descriptors,
            // ...
        })
    }
}
```

### 符号契约

每个插件**必须**导出以下符号：

| 符号 | 签名 | 必须 | 说明 |
|------|------|------|------|
| `imgcore_plugin_abi_version` | `fn() -> u32` | 是 | 返回插件支持的 ABI 版本号 |
| `imgcore_register_nodes` | `fn(&HostApiV1, &RegisterCb, *mut c_void)` | 是 | 注册插件提供的所有算子节点 |
| `imgcore_plugin_init` | `fn() -> i32` | 否 | 插件初始化，返回 0 表示成功 |
| `imgcore_plugin_fini` | `fn()` | 否 | 插件卸载前的清理 |

**重要不变量**：

1. `register_nodes` 必须在插件初始化早期调用，此时插件不应持有内部锁或其他资源
2. `init` 失败时（返回非零值），已注册的算子将被撤销
3. `fini` 调用后，插件不得再使用宿主 API 的任何引用
4. 所有跨 ABI 边界的字符串必须是以 `\0` 结尾的 UTF-8 C 字符串

### 线程安全

插件加载本身不是线程安全的——`dlopen` 在大多数平台上不是完全线程安全的。因此加载操作在全局锁下执行：

```rust
// 全局加载锁
static PLUGIN_LOAD_LOCK: Lazy<Mutex<()>> = Lazy::new(|| Mutex::new(()));

pub fn load_plugin(path: &Path, manifest: &PluginManifest) -> Result<PluginInstance, PluginError> {
    let _guard = PLUGIN_LOAD_LOCK.lock().unwrap();
    // ... 加载逻辑
}
```

加载完成后，插件的 `process` 方法在 DAG 执行器的线程池中并行调用，不受此锁限制。

---

## 沙箱与权限模型

插件运行在宿主进程内，没有操作系统级别的进程隔离。imgcore 通过**权限声明 + 运行时检查**的组合方式实现沙箱效果。

### 权限声明

插件在 `plugin.toml` 中声明其需要的权限：

```toml
[permissions]
allow_fs_read = false       # 读取文件系统
allow_fs_write = false      # 写入文件系统
allow_network = false       # 网络访问
allow_process = false       # 创建子进程
allow_env_read = false      # 读取环境变量
allow_alloc_large = true    # 大内存分配（>100MB）
```

### 权限检查机制

```mermaid
flowchart TB
    subgraph Plugin [插件代码]
        A[插件调用 host API] --> B[HostApiV1 实现]
    end

    subgraph Check [权限引擎]
        B --> C{检查权限位}
        C -->|允许| D[执行操作]
        C -->|拒绝| E[返回 PermissionDenied]
    end

    subgraph Log [审计]
        D --> F[记录审计日志]
        E --> F
    end
```

宿主 API 的每个函数在入口处检查当前插件的权限位：

```rust
// imgcore-plugin/src/permissions.rs
#[derive(Debug, Clone)]
pub struct Permissions {
    bits: u64,
}

impl Permissions {
    pub fn check(&self, flag: PermissionFlag) -> Result<(), PluginError> {
        if self.bits & (flag as u64) == 0 {
            return Err(PluginError::PermissionDenied(flag));
        }
        Ok(())
    }
}

// 在 HostApiV1 实现中:
impl HostApiV1 for PluginHost {
    fn fs_read(&self, path: &Path) -> Result<Vec<u8>, PluginError> {
        self.permissions.check(PermissionFlag::FsRead)?;
        // ... 执行读操作
    }
}
```

### 安全边界与局限

| 威胁 | 防护措施 | 局限 |
|------|---------|------|
| 无限循环 / CPU 耗尽 | DAG 执行器设有最大执行时间超时 | 超时仅对 `process` 有效 |
| 内存泄漏 | 宿主持有所有 `ImageF32` 的引用计数 | 插件自身状态泄漏无法检测 |
| 文件系统滥用 | 权限声明 + 路径白名单 | 白名单目前为整个文件系统 |
| 段错误 | 无防护（同进程） | 因此只加载经过验证的插件 |

**重要安全说明**：当前插件系统不提供进程级隔离。任何加载的插件都可以使宿主进程崩溃。未来版本可能支持通过子进程或 WebAssembly 沙箱执行插件。

---

## 生命周期管理

每个插件实例经历以下生命周期阶段：

```mermaid
stateDiagram-v2
    [*] --> Discovered: 发现插件目录
    Discovered --> Loaded: 验证通过 + dlopen
    Loaded --> Registered: register_nodes 完成
    Registered --> Initialized: init 成功
    Initialized --> Active: 正常运行
    Active --> Processing: 算子被 DAG 调用
    Processing --> Active: 处理完成
    Active --> Degraded: 部分算子失败
    Degraded --> Active: 恢复
    Active --> Unloading: 卸载请求 / 热重载
    Unloading --> [*]: fini + dlclose

    Initialized --> Unloading: init 失败
    Discovered --> [*]: 验证失败
```

### 状态定义

| 状态 | 说明 |
|------|------|
| `Discovered` | 插件清单已被解析，但未加载到内存 |
| `Loaded` | 共享库已通过 `dlopen` 加载 |
| `Registered` | 算子已注册到全局 `PluginRegistry` |
| `Initialized` | `init` 调用成功，插件完全就绪 |
| `Active` | 正常运行，可被 DAG 调度执行 |
| `Degraded` | 部分算子处理失败，但插件未完全崩溃 |
| `Unloading` | 正在执行 `fini` 和 `dlclose` |

### 生命周期管理 API

插件生命周期由 `PluginRegistry` 统一管理：

```rust
// imgcore-plugin/src/registry.rs
impl PluginRegistry {
    /// 注册一个新加载的插件
    pub fn register(&mut self, instance: PluginInstance) -> Result<PluginId, PluginError>;

    /// 卸载指定插件
    pub fn unload(&mut self, id: PluginId) -> Result<(), PluginError>;

    /// 热重载：卸载旧版，加载新版
    pub fn reload(&mut self, id: PluginId) -> Result<(), PluginError>;

    /// 获取所有已注册的算子描述符
    pub fn list_operators(&self) -> Vec<PluginNodeDescriptor>;
}
```

### 热重载

目录监视器（`WatchDog`）通过 `inotify`（Linux）或 `ReadDirectoryChangesW`（Windows）监视插件目录的变更：

```mermaid
sequenceDiagram
    participant FS as 文件系统
    participant Watch as 目录监视器
    participant Registry as PluginRegistry
    participant DAG as DAG 引擎

    FS->>Watch: 文件变更事件
    Watch->>Watch: 防抖动 500ms
    Watch->>Registry: reload(plugin_id)

    Registry->>Registry: 调用旧版 fini
    Registry->>Registry: dlclose 旧版
    Registry->>Registry: dlopen 新版
    Registry->>Registry: 调用新版 register_nodes
    Registry->>Registry: 调用 init
    Registry-->>DAG: 通知算子变更
    DAG->>DAG: 使相关节点缓存失效
```

热重载的约束条件：

1. 正在执行中的算子调用会等待完成（最多等待 5 秒超时）
2. 如果有节点正在使用该插件的算子，前端会收到 `PluginChanging` 事件
3. 热重载失败时，旧版插件不会自动恢复——需要用户手动重新加载

---

## 宿主 API

宿主 API（`HostApiV1`）是插件调用宿主功能的唯一通道。插件在 `register_nodes` 阶段接收到该 API 的引用。

### API 结构

```rust
// imgcore-plugin/src/host_api.rs
pub struct HostApiV1 {
    /// 插件权限位
    pub permissions: Permissions,

    // --- 内存管理 ---
    pub alloc: extern "C" fn(size: usize) -> *mut c_void,
    pub dealloc: extern "C" fn(ptr: *mut c_void),

    // --- 日志 ---
    pub log: extern "C" fn(level: LogLevel, msg: *const c_char),

    // --- 文件 I/O（需权限）---
    pub read_file: Option<extern "C" fn(path: *const c_char, out_len: *mut usize) -> *mut u8>,

    // --- 图像元数据查询 ---
    pub get_image_info: Option<
        extern "C" fn(image_id: u64, info: *mut ImageInfo) -> i32,
    >,

    // --- 进度报告 ---
    pub report_progress: extern "C" fn(current: u32, total: u32),
}
```

### 日志通道

插件应通过宿主 API 进行日志输出，而非直接写入 `stdout` 或 `stderr`：

```c
// 在 C 插件中
void my_operator_process(...) {
    host->log(LOG_INFO, "开始处理 vignette 算子");
    // ... 处理逻辑
}
```

宿主日志系统将插件日志与核心日志统一处理，支持级别过滤、文件输出和结构化日志。

---

## 算子注册协定

插件通过 `register_nodes` 回调向宿主注册其算子。每个算子以 `PluginNodeDescriptor` 结构描述：

```rust
// imgcore-plugin/src/descriptor.rs
pub struct PluginNodeDescriptor {
    /// 算子唯一标识，如 "vignette"
    pub id: String,
    /// 显示名称，如 "暗角 (Vignette)"
    pub display_name: String,
    /// 算子分类
    pub category: OpCategory,
    /// JSON Schema 定义参数结构
    pub schema_json: serde_json::Value,
    /// 创建算子实例的函数指针
    pub create: extern "C" fn() -> *mut c_void,
    /// 销毁算子实例
    pub destroy: extern "C" fn(*mut c_void),
    /// 设置参数
    pub set_params: extern "C" fn(*mut c_void, *const c_char) -> i32,
    /// 处理函数
    pub process: extern "C" fn(
        *mut c_void,
        ctx: *const OpContext,
        inputs: *const *const ImageF32,
        input_count: u32,
        outputs: *mut *mut ImageF32,
        output_count: *mut u32,
    ) -> i32,
}
```

### 注册示例

```c
// 在 C 插件中 —— register_nodes 实现
void imgcore_register_nodes(
    const HostApiV1* host,
    RegisterNodesCallback register,
    void* ctx
) {
    PluginNodeDescriptor desc = {
        .id = "vignette",
        .display_name = "暗角 (Vignette)",
        .category = CATEGORY_FILTER,
        .schema_json = "{ ... }",
        .create = vignette_create,
        .destroy = vignette_destroy,
        .set_params = vignette_set_params,
        .process = vignette_process,
    };
    register(ctx, &desc);
}
```

---

## 目录监视与热加载

`WatchDog` 模块在后台线程中运行，周期性地检查插件目录的变化。

### 监视策略

| 维度 | 策略 |
|------|------|
| 检测方式 | 文件系统事件（inotify / ReadDirectoryChangesW）+ 定期轮询回退 |
| 防抖动 | 500ms 窗口聚合多次变更 |
| 支持的变更 | 新增目录、修改 `.so`/`.dll`、修改 `plugin.toml` |
| 删除处理 | 标记为 `Degraded`，不卸载（防止 DAG 中断） |
| 错误重试 | 加载失败后等待 30 秒再重试 |

### 配置选项

```rust
pub struct WatchDogConfig {
    /// 启用/禁用热加载
    pub enabled: bool,
    /// 轮询间隔（毫秒），无事件系统时使用
    pub poll_interval_ms: u64,
    /// 防抖动窗口（毫秒）
    pub debounce_ms: u64,
    /// 是否监视子目录
    pub recursive: bool,
}
```

---

## 性能考量

### 加载开销

| 操作 | 耗时（典型值） | 说明 |
|------|---------------|------|
| `dlopen` `.so` | 1-5ms | 主要取决于动态链接器的工作量 |
| `plugin.toml` 解析 | <0.1ms | TOML 文件很小 |
| 算子注册 | <0.5ms | 纯内存操作 |
| `init` | 插件相关 | 插件应尽量做懒初始化 |

### 执行路径开销

插件算子的 `process` 函数通过 `extern "C"` 调用，每次调用增加约 5-15ns 的跨 ABI 边界开销（与普通函数相比）。对于百万像素级别的图像处理，此开销可忽略不计。

---

## 总结与最佳实践

| 原则 | 建议 |
|------|------|
| **最小权限** | 只声明插件确实需要的权限 |
| **懒初始化** | `init` 中只做轻量设置，资源密集操作推迟到首次 `process` |
| **错误处理** | 所有 `process` 路径返回有意义的错误码 |
| **线程安全** | 插件算子必须是 `Send + Sync`，可能被多线程同时调用 |
| **版本兼容** | 用 `min_version` / `max_version` 精确声明 ABI 兼容范围 |
| **日志** | 使用宿主 API 的 `log` 函数而非直接打印 |
| **性能** | 避免在 `process` 中执行昂贵的文件 I/O 或内存分配 |
