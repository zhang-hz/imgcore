# imgcore-plugin：动态加载、清单、生命周期与沙箱

## 概述

`imgcore-plugin` 是 PhotoPipeline 的插件系统，负责在运行时动态加载外部算子库。插件系统的设计目标是让第三方开发者能够用 Rust（或其他通过 C FFI 兼容的语言）编写自定义图像处理算子，打包为 `.imgplugin` 文件，在不修改主程序的情况下扩展 PhotoPipeline 的功能。

插件系统是一个复杂的安全敏感层——不合规范的插件可能导致内存损坏、性能下降或隐私泄露。因此 `imgcore-plugin` 在提供扩展能力的同时，实施了严格的沙箱机制和生命周期管理。

## 插件架构

```mermaid
flowchart TD
    subgraph "PhotoPipeline 主进程"
        PM[PluginManager]
        OR[OpRegistry<br/>算子注册表]
        DAG[DAG 引擎]
    end

    subgraph "插件宿主"
        P1[插件 A<br/>imgplugin]
        P2[插件 B<br/>imgplugin]
    end

    subgraph "沙箱层"
        SB1[沙箱 A<br/>限制权限]
        SB2[沙箱 B<br/>限制权限]
    end

    PM -->|加载| P1
    PM -->|加载| P2
    P1 -->|注册算子| OR
    P2 -->|注册算子| OR
    DAG -->|执行| P1
    DAG -->|执行| P2
    P1 -.-> SB1
    P2 -.-> SB2
```

### PluginManager

`PluginManager` 是插件系统的入口点，管理插件的发现、加载、初始化和卸载：

```rust
pub struct PluginManager {
    /// 已加载的插件
    loaded_plugins: HashMap<PluginId, LoadedPlugin>,
    /// 插件搜索路径
    search_paths: Vec<PathBuf>,
    /// 允许/禁止的插件列表
    permission_list: PluginPermissionList,
    /// 安全策略
    security_policy: SecurityPolicy,
    /// 日志
    log: PluginLogger,
}

impl PluginManager {
    /// 创建插件管理器，指定搜索路径
    pub fn new(search_paths: Vec<PathBuf>) -> Self;

    /// 发现搜索路径中的所有插件
    pub fn discover(&self) -> Vec<PluginManifest>;

    /// 加载并初始化插件
    pub fn load(&mut self, id: &PluginId) -> Result<PluginHandle, PluginError>;

    /// 卸载插件
    pub fn unload(&mut self, handle: PluginHandle) -> Result<(), PluginError>;

    /// 重新加载插件（开发热加载）
    pub fn reload(&mut self, handle: PluginHandle) -> Result<(), PluginError>;

    /// 获取所有已加载插件的列表
    pub fn list_loaded(&self) -> Vec<&LoadedPlugin>;
}
```

## 插件格式

每个插件打包为 `.imgplugin` 文件（实际上是 ZIP 压缩包）：

```
my_filter.imgplugin/
├── manifest.json          # 插件清单文件
├── libmy_filter.so        # 编译的动态库
│                          # (Linux: .so, macOS: .dylib, Windows: .dll)
├── assets/                # 资源文件
│   ├── icon.png           # 插件图标
│   └── thumbnail.png      # 插件效果预览图
└── schemas/               # 预定义的 JSON Schema
    └── params.json        # 参数 schema（可选覆盖）
```

### 插件清单

`manifest.json` 是插件的元数据描述文件：

```json
{
  "id": "com.example.my-filter",
  "name": "My Artistic Filter",
  "version": "1.2.0",
  "min_app_version": "0.10.0",
  "max_app_version": "1.0.0",

  "description": "A creative artistic filter for photo manipulation",
  "author": {
    "name": "Example Corp",
    "email": "plugins@example.com",
    "website": "https://example.com/plugins"
  },

  "license": "MIT",

  "entry_points": {
    "library": "libmy_filter.so",
    "init_fn": "plugin_init",
    "deinit_fn": "plugin_deinit"
  },

  "operators": [
    {
      "id": "com.example.my-filter:oil_paint",
      "name": "Oil Paint Effect",
      "category": "Filter",
      "version": "1.0.0",
      "description": "Simulates an oil painting effect"
    },
    {
      "id": "com.example.my-filter:watercolor",
      "name": "Watercolor Effect",
      "category": "Filter",
      "version": "1.0.0",
      "description": "Simulates a watercolor painting effect"
    }
  ],

  "permissions": [
    "filesystem:read",
    "network:api.example.com"
  ],

  "capabilities": {
    "gpu_accelerated": false,
    "parallel_processing": true,
    "requires_color_management": true
  },

  "checksums": {
    "libmy_filter.so": "sha256:e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
  }
}
```

### 清单验证

加载时，`PluginManager` 对清单进行严格验证：

1. **格式验证**：JSON 结构完整，所有必填字段存在。
2. **ID 唯一性**：插件 ID 和算子 ID 不能与已加载的冲突。
3. **版本兼容性**：`min_app_version` <= 当前应用版本 <= `max_app_version`。
4. **签名验证**（可选）：如果插件已签名，验证签名是否来自受信任的证书链。
5. **校验和验证**：计算动态库的 SHA-256 是否与清单中声明的一致。

## 动态加载

### 跨平台加载

动态加载基于 `libloading` crate，提供跨平台 API：

```rust
struct DynamicLibrary {
    lib: Library,
    init_fn: Symbol<'static, PluginInitFn>,
    deinit_fn: Symbol<'static, PluginDeinitFn>,
}

/// C FFI 初始化函数签名
type PluginInitFn = unsafe extern "C" fn(
    api: *const PluginApi,
) -> PluginStatus;

/// C FFI 反初始化函数签名
type PluginDeinitFn = unsafe extern "C" fn() -> PluginStatus;
```

### PluginApi 结构

主程序向插件暴露的 API 表：

```rust
#[repr(C)]
pub struct PluginApi {
    pub size: usize,  // 结构体大小（版本兼容）

    // 算子注册
    pub register_operator: Option<extern "C" fn(
        id: *const c_char,
        create_fn: extern "C" fn() -> *mut c_void,
    ) -> i32>,

    // 资源访问
    pub get_resource: Option<extern "C" fn(
        path: *const c_char,
    ) -> *mut c_void>,

    // 日志输出
    pub log: Option<extern "C" fn(
        level: LogLevel,
        message: *const c_char,
    )>,

    // 请求沙箱权限
    pub request_permission: Option<extern "C" fn(
        permission: *const c_char,
    ) -> i32>,

    // 获取应用版本
    pub get_app_version: Option<extern "C" fn() -> *const c_char>,
}
```

`PluginApi` 使用版本化的结构体大小（`size` 字段），使得未来的扩展可以追加新的 API 函数指针而不破坏现有插件的 ABI 兼容性。

## 生命周期管理

```mermaid
stateDiagram-v2
    [*] --> Discovered: 在搜索路径中发现
    Discovered --> Loading: 用户请求加载
    Loading --> Loaded: dlopen + init 成功
    Loading --> Error: 加载失败
    Loaded --> Active: 算子被注册到 OpRegistry
    Active --> Suspended: 内存压力 / 用户暂停
    Suspended --> Active: 重新激活
    Active --> Unloading: 用户请求卸载 / 更新
    Unloading --> [*]: dlclose

    Error --> [*]: 清理
```

### 加载步骤

1. **发现**：扫描搜索路径中的所有 `.imgplugin` 文件，读取并解析清单。
2. **验证**：执行清单和签名验证。
3. **打开动态库**：调用 `dlopen` / `LoadLibrary` / `dlopen_preflight`。
4. **解析符号**：定位 `init_fn` 和 `deinit_fn`。
5. **调用 init_fn**：传递 `PluginApi` 指针，插件在此函数中注册算子。
6. **注册算子**：插件调用 `api.register_operator` 为每个算子提供工厂函数。
7. **标记为 Active**：插件及其算子可以被 DAG 引擎使用。

### 卸载步骤

1. **停止使用**：标记该插件的所有算子为不可用，阻止新的执行请求。
2. **等待完成**：等待正在执行的算子任务完成（或超时取消）。
3. **调用 deinit_fn**：插件清理自身状态。
4. **关闭动态库**：调用 `dlclose`。
5. **移除注册**：从 `OpRegistry` 中移除该插件的算子。

## 沙箱机制

### 权限系统

插件必须声明其需要使用的权限。用户在插件加载时被提示授予权限：

```rust
pub enum Permission {
    /// 文件系统读取权限
    FileSystemRead,
    /// 文件系统写入权限
    FileSystemWrite,
    /// 网络访问权限（可限定域名）
    Network { allowed_hosts: Vec<String> },
    /// 进程执行权限
    ProcessExecution,
    /// 环境变量访问
    EnvironmentAccess,
    /// GPU 计算权限
    GpuCompute,
    /// 剪贴板访问
    ClipboardAccess,
}
```

权限在插件加载时授予，在运行时由 `SecurityPolicy` 强制执行：

```rust
pub struct SecurityPolicy {
    granted: HashSet<Permission>,
    denied: HashSet<Permission>,
    fs_whitelist: Vec<PathBuf>,      // 允许访问的文件路径前缀
    fs_blacklist: Vec<PathBuf>,      // 禁止访问的文件路径
}

impl SecurityPolicy {
    pub fn check_permission(&self, perm: &Permission) -> bool;
    pub fn check_file_access(&self, path: &Path, write: bool) -> bool;
}
```

### 执行隔离

插件在同一个操作系统进程中运行（不启用子进程隔离），但有如下限制：

1. **Panic 安全**：所有插件代码调用包装在 `catch_unwind` 中，防止 panic 传播。
2. **内存限制**：通过 `ResourceManager` 跟踪插件的内存分配，超过配额时触发 OOM 处理。
3. **执行超时**：插件算子的 `execute` 调用有超时，超过时间会被取消。
4. **文件系统隔离**：写入操作重定向到应用沙箱目录下的插件专属子目录。

### 线程安全

插件运行在主程序的线程池中。插件算子必须实现 `Send + Sync`。SDK 中的宏会自动为算子结构体派生这两个 trait。

## 热加载

热加载允许在应用运行时更新插件，无需重启：

```rust
impl PluginManager {
    pub fn reload(&mut self, handle: PluginHandle) -> Result<(), PluginError> {
        // 1. 记录当前需要重新加载的插件
        let plugin_id = self.plugin_id(handle);

        // 2. 卸载旧版
        self.unload(handle)?;

        // 3. 清除该插件相关的缓存
        self.clear_plugin_cache(&plugin_id);

        // 4. 重新加载新版
        let new_handle = self.load(&plugin_id)?;

        // 5. 通知 DAG 引擎更新算子引用
        self.notify_graph_update(&plugin_id);

        Ok(())
    }
}
```

开发工作流：开发者修改插件代码 → 编译 → PhotoPipeline 中触发热加载 → 效果即时生效，无需重启应用。

## 版本兼容性

### 插件 API 版本

```rust
pub struct PluginApiVersion {
    /// API 主版本号（不兼容变更）
    pub major: u32,
    /// API 次版本号（向后兼容的扩展）
    pub minor: u32,
}
```

当前 API 版本为 `1.0`。主程序在创建 `PluginApi` 时设置版本，插件在 `init_fn` 中可以检查版本以决定是否兼容。

### 向后兼容策略

- 添加新的 API 函数：通过追加 `PluginApi` 结构体末尾的新字段实现。插件的 SDK 头文件使用 `offset_of` 风格宏在新旧结构体之间透明地工作。
- 移除/修改 API 函数：需要增加主版本号。主程序支持加载多个主版本的插件，为每个版本提供对应的 API 结构体。

## 签名与验证

插件包可以进行数字签名以验证其来源和完整性：

```rust
pub struct PluginSignature {
    pub algorithm: SignatureAlgorithm,
    pub signature: Vec<u8>,
    pub certificate: Vec<u8>,
    pub signing_time: DateTime<Utc>,
}

pub enum SignatureAlgorithm {
    Ed25519,
    EcdsaP256,
    EcdsaP384,
    RsaPkcs1v15Sha256,
    RsaPssSha256,
}
```

签名验证流程：
1. 读取清单文件内容。
2. 按 JSON Canonicalization Scheme（JCS）规范化。
3. 计算规范化内容的哈希。
4. 使用签名者的公钥验证签名。
5. 验证证书链是否到受信任的根证书。

未签名的插件可以加载，但向用户显示"未验证的开发者"警告。

## 资源管理

插件算子可能消耗大量内存。系统通过 `ResourceManager` 统一管理：

```rust
impl ResourceManager {
    /// 插件申请内存时的回调
    pub fn track_allocation(&self, plugin_id: &PluginId, size: usize) -> Result<(), ResourceError>;

    /// 查询插件的当前内存使用
    pub fn plugin_memory_usage(&self, plugin_id: &PluginId) -> ResourceUsage;

    /// 获取所有插件的内存使用统计
    pub fn memory_stats(&self) -> HashMap<PluginId, ResourceUsage>;
}
```

当系统整体内存压力高时，优先挂起"重内存"的插件，释放其缓存数据。

## 日志与事件

插件有自己的日志通道，在 UI 中以"插件名称"为前缀显示：

```rust
pub struct PluginLogger {
    log_sender: crossbeam_channel::Sender<PluginLogEntry>,
}

pub struct PluginLogEntry {
    pub plugin_id: PluginId,
    pub level: LogLevel,
    pub message: String,
    pub timestamp: DateTime<Utc>,
}
```

插件系统还发布事件供其他模块监听：

```rust
pub enum PluginEvent {
    PluginLoaded { id: PluginId, operators: Vec<OperatorId> },
    PluginUnloaded { id: PluginId },
    PluginError { id: PluginId, error: PluginError },
    PermissionRequested { id: PluginId, permission: Permission, granted: bool },
}
```

## 代码规模估算

| 组件 | 预计行数 |
|------|----------|
| PluginManager | ~400 |
| PluginManifest 解析与验证 | ~350 |
| 动态加载（跨平台） | ~300 |
| PluginApi 定义 | ~150 |
| 生命周期管理 | ~250 |
| 沙箱与权限系统 | ~400 |
| 文件系统隔离 | ~200 |
| 签名验证 | ~350 |
| 资源管理 | ~200 |
| 插件发现 | ~150 |
| 热加载 | ~200 |
| 日志与事件 | ~150 |
| 测试 | ~350 |
| **合计** | **~3,450** |

## 安全考虑

| 威胁 | 缓解措施 |
|------|----------|
| 恶意插件读取隐私照片 | 文件系统权限控制，默认只读插件目录 |
| 插件无限循环导致主程序挂起 | 执行超时，`catch_unwind` 隔离 |
| 插件内存泄漏 | 每插件内存配额，超限后卸载 |
| 插件使用有漏洞的第三方库 | 静态链接沙箱，最小权限原则 |
| 插件包中替换动态库 | 清单中的 SHA-256 校验和验证 |
| 降级攻击（加载旧版本） | `max_app_version` 限制 |
| 竞争条件（多插件同时修改全局状态） | 禁止全局可变状态，强制 `Send + Sync` |
