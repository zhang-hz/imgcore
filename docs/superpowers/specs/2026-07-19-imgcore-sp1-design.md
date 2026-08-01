# imgcore SP1 设计 spec:Rust 核心 + 插件运行时 + DAG 引擎

- **日期**: 2026-07-19
- **作者**: imgcore 项目架构设计会话(用户与 superpowers:brainstorming)
- **范围**: 子项目 1 / 4 (`SP1`)
- **关联仓库**: PhotoPipeline

> **本文档为设计 spec**,不包含实现代码。所有接口均以"职责 / 输入 / 输出 / 不变量 / 错误"五元组描述,实现时由代码填充。

---

## 目录

1. [全局架构与子项目拆分](#1-全局架构与子项目拆分)
2. [SP1 范围与不在范围内](#2-sp1-范围与不在范围内)
3. [SP1 架构总览](#3-sp1-架构总览)
4. [SP1 模块布局](#4-sp1-模块布局)
5. [关键接口契约](#5-关键接口契约)
6. [数据流与时序](#6-数据流与时序)
7. [完备性深度审视](#7-完备性深度审视)
8. [测试策略](#8-测试策略)
9. [验收标准](#9-验收标准)
10. [工作量与时间线](#10-工作量与时间线)
11. [风险与缓解](#11-风险与缓解)
12. [附录:SP1 → SP2/3/4 接口边界](#12-附录sp1--sp234-接口边界)
13. [附录:DIY vs Crate 调研对比](#13-附录diy-vs-crate-调研对比)
14. [附录:术语表](#14-附录术语表)

---

## 1. 全局架构与子项目拆分

### 1.1 项目定义

**imgcore** 是一套对标 Darktable / RAW Therapee 的专业摄影师图像处理平台,覆盖:
- RAW 解码(主流厂牌)+ 标准格式输入
- 高质量编码输出(JPEG-XL、AVIF、HEIF 10bit 444、JPEG、PNG、TIFF、WebP,全参数可调)
- 32 位浮点端到端图像处理管线
- 批量并行处理
- EXIF 编辑 / GPS 地图搜索与选点(多底图厂商)/ 时间移动 / 3D LUT / ICC 色彩管理
- 插件式功能(可后期加载)
- DAG 节点编辑(插件可 DAG 连接,自由组合)
- 现代化 GUI(对标 Darktable 体验)
- Linux + Windows 跨平台

### 1.2 全局决策

| 维度 | 决定 |
|------|------|
| 目标用户 | 专业摄影师 / 调色师,对标 Darktable / RAW Therapee |
| 许可证 | 自用,不分发,任意许可证 OK |
| 前端 | Web(React + Three.js 节点编辑器 + JSON Schema 自动 UI) |
| 桌面包装 | Tauri 2 |
| 后端 / 核心 | Rust |
| 跨平台 | vcpkg + cargo-vcpkg |
| 32 位浮点范围 | 写入强制 32 位,预览可 16 位(WebGL) |
| 输入格式 | 主流 RAW(DNG / CR2 / NEF / ARW / RAF / ORF / PENTAX)+ 标准(JPEG / PNG / TIFF) |
| 输出格式 | 全格式 + 全参数(Darktable 级别:JPEG-XL / AVIF / HEIF 10bit 444 / JPEG / PNG / TIFF / WebP) |
| 并行 | 文件级 rayon(后台 worker 池) |
| 分组 | 用户手动 + 拍摄日期(Lightroom 风格) |
| EXIF / 元数据 | 完整 EXIF + IPTC + XMP + MakerNote |
| GPS 底图 | 高德 + 百度 + Google + 地点搜索(中国本土) |
| 3D LUT | Iridas `.cube` 三维三线性插值 |
| 色彩空间 | 完整 ICC v4.4(任意 profile 互转,Display P3 / ProPhoto / ACES / Rec.2020) |
| 时间移动 | EXIF DateTime + delta 偏移 |
| 插件能力 | DAG 节点 + UI 插件(动态加载),格式内置(不作为插件) |
| 插件参数 | JSON Schema 自动生成 UI(slider / number / enum / curve / HLS / lensfun / brush / 层次结构) |
| DAG | 完整编辑器(拖拽 / 连线 / 参数面板 / 多选 / 启用禁用 / 缩放) |
| 预览 | 交互式 + 多层缩略图(原图 / 处理后) |

### 1.3 子项目拆分(中型拆 4 个)

按依赖顺序排列:

#### SP1: Rust 核心 + 插件运行时 + DAG 引擎

**本文档的核心范围。**

#### SP2: 格式 I/O + 色彩 / 元数据

- LibRaw 集成(主流 RAW)
- JPEG-XL / AVIF / HEIF 10bit 444 编码(全参数)
- 完整 EXIF + IPTC + XMP + MakerNote 写文件
- 完整 ICC v4.4 色彩管理
- 3D LUT(Iridas `.cube`,三维插值)
- 时间移动实际写入
- 多底图(Gaode / Baidu / Google + 地点搜索)
- 输入 / 输出节点实际接入

#### SP3: Tauri 后端 + 批处理 + 分组

- Tauri 命令 + 事件桥
- 文件级 rayon 后台 worker 池
- 分组策略(用户手动 / 拍摄日期)
- 缩略图生成后台 service
- LightRoom 风格虚拟滚动
- 跨平台文件系统集成

#### SP4: Web 前端 + 节点编辑器

- React + TypeScript + Vite
- Three.js / Rete.js / ReactFlow 节点编辑器
- JSON Schema 自动 UI(rjsf / react-jsonschema-form)
- 多层缩略图预览
- 配色(Darktable 审美 + 暗色 / 亮色)
- Tauri 桥接(invoke / listen)
- 打包 + 跨平台分发

### 1.4 依赖链

```
SP1 (核心 + DAG + 插件) ─┐
                         ├──→ SP2 (I/O + 色彩) ──┐
                         │                         ├──→ SP3 (Tauri 后端 + 批处理)
                         │                         │           │
                         └────────────────────────┘           └──→ SP4 (Web 前端)
```

SP4 可与 SP3 并行设计(共享 Tauri invoke 协议即可)。

---

## 2. SP1 范围与不在范围内

### 2.1 SP1 包含

| 范畴 | 内容 |
|------|------|
| 图像数据结构 | ImageF32 + AlignedVec + ColorSpaceTag + IccProfile + Orientation + PremultipliedAlpha + GainMap + MetaDataBag |
| 算子 SDK | 完整 ~40 trait 声明(SP1 实现 10 个示例,其余作为空接口契约) |
| 内置算子 | input / output / exposure_brightness / tone_curve / levels / white_balance / contrast_sat_vibrance / crop_rotate_flip / metadata / colorspace(ICC) |
| 插件 ABI | extern "C" + dlopen + manifest.json + ABI v1/v2 + lifecycle + PluginContext host API |
| JSON Schema | 全部参数类型 + custom widget hook(curve / MaskHLS / lensfun / rectangle / brush 等) |
| DAG 引擎 | petgraph + Lazy + 节点缓存 + smart debounce + cancel token + 批量预览 + 实时预览开关 + 撤销 / 重做 + 持久化 |
| 元数据 | imgcore-meta + ExifData + IptcData + XmpData + MakerNoteData + EditRecord |
| 错误处理 | 聚合 + 恢复 + watchdog |
| 可观测性 | tracing + metrics + 评估监控 |
| 资源管理 | 文件句柄 LRU + 内存预算 + Arena 分配 |
| 统计 | histogram + waveform + pixel sample + region stats |
| GPU | 接口预留(默认关闭) |
| 测试 | 单元 + 集成 + 50 E2E + visual diff + criterion + fuzzing + ASAN/TSAN/MIRI |
| 文档 | docs.rs + 插件作者手册 + 3-5 示例插件 |
| 依赖 | lcms2(仅 C 库 via vcpkg)+ 11 个 Rust crate |

### 2.2 SP1 不包含(转交 SP2+)

- 实际格式 I/O(LibRaw / libjxl / libavif / libheif)→ SP2
- 完整 ICC 色彩管理扩展 → SP2
- 完整 EXIF / IPTC / XMP 写文件 → SP2
- 时间移动实际写入 → SP2
- GPS 多底图 SDK(Gaode / Baidu / Google)→ SP3
- Tauri 后端层 → SP3
- Web 节点编辑器 → SP4
- C2PA / 数字签名 → SP5+
- GPU 编译算子到 shader → SP5+
- 多窗口 / 远程会话 → SP5+

---

## 3. SP1 架构总览

```
┌─────────────────────────────────────────────────────────────┐
│ imgcore (Rust library + 共享 ABI .so/.dll)                  │
├─────────────────────────────────────────────────────────────┤
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────────┐   │
│  │ Image Buffer │  │   Operator   │  │  Plugin Runtime  │   │
│  │   (F32 RGBA) │  │     SDK      │  │ (extern "C")     │   │
│  │              │  │              │  │                  │   │
│  │ Aligned,     │  │ ~40 traits   │  │ dlopen + manifest│   │
│  │ Arc<CoW>,    │  │ 10 builtin   │  │ v1/v2 negot.     │   │
│  │ ICC tagged   │  │ samples      │  │ host API surface │   │
│  │ + orient/    │  │              │  │                  │   │
│  │ premeta/gain │  │              │  │                  │   │
│  │ + meta bag   │  │              │  │                  │   │
│  └──────┬───────┘  └──────┬───────┘  └────────┬─────────┘   │
│         │                 │                   │             │
│         └────────┬────────┴──────────┬─────────┘             │
│                  ▼                   ▼                        │
│         ┌─────────────────┐  ┌──────────────┐               │
│         │   DAG Engine    │  │  JSON Schema │               │
│         │                 │  │  Parameters  │               │
│         │ topo + Lazy     │  │              │               │
│         │ + node cache    │  │ draft-07     │               │
│         │ + smart debounce│  │ + host hooks │               │
│         │ + cancel token  │  │              │               │
│         │ + undo/redo     │  │              │               │
│         │ + persistence   │  │              │               │
│         │ + metrics       │  │              │               │
│         └────────┬────────┘  └──────────────┘               │
│                  │                                           │
│                  ▼                                           │
│         ┌─────────────────────────────────────┐             │
│         │ GPU Backend (Optional, off by def.) │             │
│         │       wgpu / vulkan-shader           │             │
│         └─────────────────────────────────────┘             │
├─────────────────────────────────────────────────────────────┤
│ External: lcms2 (C lib, vendored via vcpkg)                  │
└─────────────────────────────────────────────────────────────┘
```

### 3.1 关键不变量

1. **32 位浮点端到端** —— 所有算子在 f32 RGBA 平面上工作
2. **插件 ABI = extern "C"** —— 与 Rust ABI 无关
3. **DAG Lazy** —— 仅在被需求时计算
4. **算子级 rayon 并行** —— 算子内部可并行,DAG 节点间为拓扑序
5. **错误隔离** —— 单节点失败不污染 DAG,聚合后上报

---

## 4. SP1 模块布局

`imgcore-core` workspace,内部 8 个 crate + 配套 dirs:

| crate | 职责 | LOC |
|------|------|------|
| `imgcore-buffer` | ImageF32 + AlignedVec + ColorSpaceTag + IccProfile + Orientation + PremultipliedAlpha + GainMap | ~600 |
| `imgcore-meta` | MetaDataBag + ExifData + IptcData + XmpData + MakerNoteData + EditRecord | ~600 |
| `imgcore-ops-sdk` | ~40 个 trait 声明(对外契约) | ~600 |
| `imgcore-ops-builtin` | 10 个内置算子实现 | ~900 |
| `imgcore-dag` | DAG(petgraph)+ 调度器 + 缓存 + smart debounce + cancel token + undo/redo + 持久化 + 事件总线 | ~1500 |
| `imgcore-plugin` | 插件 ABI + dlopen 加载器 + manifest 解析 + lifecycle + host API + 权限模型 | ~1500 |
| `imgcore-schema` | JSON Schema 校验 + 自定义 widget hook | ~600 |
| `imgcore-gpu` | wgpu 抽象(默认关闭) | ~200 |
| `imgcore-test-utils` | Fixture framework + mock 插件 framework | ~400 |
| workspace 之外 | tests + docs + CI + examples | ~2700 |
| **合计** | | **~9600 LOC** |

`examples/plugins/` 提供 3-5 个示例插件,`docs/plugin-author.md` 提供插件作者手册。

---

## 5. 关键接口契约

> 约定:每个接口用"职责 / 输入 / 输出 / 不变量 / 错误"五元组描述。

### 5.1 ImageF32

| 项 | 说明 |
|---|------|
| **职责** | 表示一张 32 位浮点 RGBA / RGB / mono 图像,管线基本数据单元 |
| **输入** | 创建 = (width, height, channels, alignment-stride, color-space-tag, optional ICC profile, pixel data) |
| **输出** | 暴露 = (dimensions, channels, color-space, ICC profile, orientation, premultiplied, gain map ref, metadata ref, raw pixel slice, image_id) |
| **不变量** | - 像素起始地址按 64 字节对齐(行对齐)<br>- 行字节数 = `width × channels × 4`,stride 为 alignment 倍数,stride ≥ 行字节数<br>- color-space-tag 与 ICC profile 一致<br>- pixel data 长度 = `stride × height / 4`<br>- 浮点 NaN/Inf 由算子保证消除(管线出口) |
| **错误** | 创建时 alignment 不是 2 的幂 → 拒绝;数据长度不匹配 → 构造失败 |

### 5.2 Arc Copy-on-Write 共享

| 项 | 说明 |
|---|------|
| **职责** | 多消费者共享同一份图像数据,直到某消费者需写入 |
| **输入** | 消费者持有一个共享句柄(引用计数共享指针) |
| **输出** | 读访问 = 零拷贝;写访问 = 独占时原地修改,否则克隆新副本 |
| **不变量** | 共享期间原始数据不可被并行写;读访问不阻塞 |
| **错误** | 克隆时 OOM → 返回错误,不 panic;原图像保留有效 |

### 5.3 ImageOp trait

| 项 | 说明 |
|---|------|
| **职责** | 算子节点抽象(input / output / 内置 / 插件)统一接口 |
| **输入** | id(全局唯一);schema(JSON Schema);params(当前参数值);inputs(上游图像数组) |
| **输出** | outputs(下游图像数组) |
| **不变量** | - id 全局唯一<br>- schema ↔ params 类型一致<br>- process() 必须是纯函数(同 input + params → 同 output,与顺序 / 线程数无关)<br>- Send + Sync<br>- 不主动分配新图像对象,除非 output 与 input 尺寸 / 通道不同 |
| **错误** | 输入尺寸 / 通道 / 色彩空间不匹配 → `InvalidInput`;params 不匹配 schema → `SchemaError`;内部 panic → `InternalError`;I/O 失败 → `IOError` |

### 5.4 OpContext

| 项 | 说明 |
|---|------|
| **职责** | 调度器提供给算子的执行环境 |
| **输入** | 调度器创建 |
| **输出** | 算子读 thread_pool / 调 progress / 检查 cancel_token |
| **不变量** | thread_pool 生命周期长于所有算子调用;progress 频率 ≤ 60 Hz |

### 5.5 Graph(DAG 数据结构)

| 项 | 说明 |
|---|------|
| **职责** | DAG 数据结构(节点 + 边)与缓存 |
| **输入** | 节点 + 边连接描述 |
| **输出** | 拓扑序 / invalidate 传播路径 / 缓存命中率 / 导出 JSON |
| **不变量** | 无环(插入时检测);节点 id 唯一;端口连接时 src / dst 色彩空间与通道兼容 |
| **错误** | 检测到环 → 拒绝;类型不兼容 → 拒绝 |

### 5.6 Scheduler

| 项 | 说明 |
|---|------|
| **职责** | 接收参数变化 / 评估请求,以 Lazy + Smart debounce 调度重算 |
| **输入** | param 变化事件、evaluate 请求、cancel token |
| **输出** | evaluate 结果通过 channel 通知,进度可观察,事件总线广播 |
| **不变量** | - 滑块类连续参数:停止 100ms 后重算<br>- 离散参数(按钮 / 枚举 / 复选框):立即重算<br>- 曲线 / 数组类:停止 50ms 后重算<br>- 用户可配置关闭实时预览 |
| **错误** | evaluate 失败 → 不丢失事件,标记节点 failed 但其他分支继续 |

### 5.7 插件 ABI 版本符号 `imgcore_plugin_abi_version`

| 项 | 说明 |
|---|------|
| **职责** | 插件导出此符号,声明其**偏好的(当前)**ABI 版本号 |
| **输出** | uint32 版本号(单一值) |
| **不变量** | 此值必须在 manifest.json 声明的 `[abi_min, abi_max]` 范围内;主程序协商时以 manifest 的范围为准,本符号仅供运行时日志与诊断使用 |

### 5.8 插件注册入口 `imgcore_register_nodes`

| 项 | 说明 |
|---|------|
| **职责** | 插件在加载时被调用,通过 host API 注册节点描述符 |
| **输入** | host 句柄、register 函数指针、register 上下文 |
| **输出** | 副作用:调用 register 注册一个或多个节点描述符 |
| **不变量** | 线程安全(多线程并行加载);不持久持有 host 指针 |
| **错误** | 返回 0 = 成功,非 0 = 错误(主程序拒绝加载) |

### 5.9 HostApiV1

| 项 | 说明 |
|---|------|
| **职责** | 主程序提供给插件的系统服务接口 |
| **能力** | 日志(emitter);对齐分配 / 释放;locale 字符串查找;读取主程序只读全局配置;emit_event 异步事件 |
| **不变量** | ABI 版本必须 ≤ 插件声明支持;函数指针集合固定 |

### 5.10 PluginNodeDescriptor

| 项 | 说明 |
|---|------|
| **职责** | 描述插件中一个节点的全部元数据 + 生命周期 |
| **字段** | - 节点 id 与 display name(UTF-8)<br>- schema(JSON Schema 字符串)<br>- 节点上下文大小(私有字节数)<br>- create / destroy / set_params / process 函数指针 |
| **不变量** | 函数指针集合非空;ABI 版本嵌入;schema 合法可解析 |

### 5.11 PluginManifest(manifest.json)

| 项 | 说明 |
|---|------|
| **职责** | 静态描述插件元信息,主程序在加载 .so / .dll 前先读 manifest.json |
| **字段** | name / version / author / description;入口函数名(默认 `imgcore_register_nodes`);abi_min / abi_max;provided capabilities(节点、自定义 widget、文件 I/O) |
| **不变量** | manifest 必填字段存在;abi_min ≤ abi_max;JSON 合法 |

### 5.12 JSON Schema validate

| 项 | 说明 |
|---|------|
| **职责** | 校验参数值是否匹配 schema(JSON Schema draft-07) |
| **输入** | schema;param value(JSON) |
| **输出** | OK 或错误 |
| **不变量** | 标准 draft-07 语义 |
| **错误** | 类型不匹配 / 必填缺失 / 范围越界 / enum 不匹配 |

### 5.13 CustomWidget hook

| 项 | 说明 |
|---|------|
| **职责** | 允许插件声明需要主程序渲染的自定义 UI widget |
| **输入** | widget kind 名称(curve / MaskHLS / lensfun / rectangle / brush 等)+ 用户上下文(canvas 数据) |
| **输出** | 渲染元素 + 交互事件 → 参数更新 |
| **不变量** | 标准 widget 集合固定;插件可新增 widget kind(经 host API 注册);参数值经 validate() 校验 |

### 5.14 MetaDataBag

| 项 | 说明 |
|---|------|
| **职责** | 一张图像的全部元数据集合 |
| **输入** | 创建 = (ExifData, IptcData, XmpData, MakerNoteData, EditRecord[], user_tags, rating, c2pa_manifest) |
| **输出** | 暴露 = (各分量 + 元数据查询接口) |
| **不变量** | - ExifData 与 IPTC / XMP 不矛盾(若同一字段出现,以 EXIF 为准)<br>- EditRecord append-only<br>- rating ∈ [-1, 5](-1=reject,0=无,1-5=评分)<br>- user_tags 为 normalized 字符串数组 |
| **错误** | 构造时字段类型校验失败 → 拒绝 |

### 5.15 撤销 / 重做栈

| 项 | 说明 |
|---|------|
| **职责** | 存储用户对 DAG 的操作历史,支持撤销 / 重做 |
| **输入** | 用户操作(参数变更、添加节点、删除节点、连接变更) |
| **输出** | DAG 状态可前后移动 |
| **不变量** | UndoStack 与 DAG 平级,不污染 DAG 状态;新操作清空 RedoStack;EditRecord 不可变 |

### 5.16 持久化

| 项 | 说明 |
|---|------|
| **职责** | export_json / import_json,DAG preset 序列化 |
| **输入** | Graph + 节点描述符 + 边列表 + metadata(name, created_at 等) |
| **输出** | JSON;可写盘(`~/.imgcore/presets/<hash>.json`) |
| **不变量** | JSON Schema draft-07 兼容;version 字段显式;import 时若 schema version 不匹配 → 迁移或拒绝 |

### 5.17 ROI / Rect

| 项 | 说明 |
|---|------|
| **职责** | 区域内处理的区域定义 |
| **输入** | (x, y, width, height) |
| **输出** | 与 ImageF32 配合,支持基于 ROI 的算子处理 |
| **不变量** | width > 0, height > 0, ROI 在图像边界内 |

### 5.18 EventBus(事件总线)

| 项 | 说明 |
|---|------|
| **职责** | 节点 failed / cache hit / progress 等状态变化广播到所有监听者(UI / metrics / tracing) |
| **输入** | 事件 + payload |
| **输出** | 异步广播给订阅者 |
| **不变量** | 多生产者 / 多消费者;事件类型枚举固定;不丢失关键事件 |

### 5.19 文件句柄 LRU

| 项 | 说明 |
|---|------|
| **职责** | 批量处理 N 张图时不重复 open / close |
| **输入** | 文件路径 |
| **输出** | 文件句柄(打开状态) |
| **不变量** | LRU + 内存预算(总句柄数 / 占内存上限) |

### 5.20 错误聚合节点

| 项 | 说明 |
|---|------|
| **职责** | 单次 evaluate 收集所有节点失败的错误,不短路 |
| **输入** | 节点执行结果 |
| **输出** | errors hashmap(node_id → `Vec<OpError>`) |
| **不变量** | 一个失败不应阻止其他节点评估 |

### 5.21 Cancel Token

| 项 | 说明 |
|---|------|
| **职责** | 用户中止评估 / 切换图 |
| **输入** | cancel 请求 |
| **输出** | 调度器与算子定期检查 token |
| **不变量** | 算子每个 evaluate step 之前检查;用户切换图 → 触发 cancel |

---

## 6. 数据流与时序

### 6.1 插件加载时序

```
[主程序启动]
   ↓
[读取 plugins/<name>/manifest.json]
   ↓ 解析失败 → 拒绝
   ↓
[vcpkg dlopen plugins/<name>/lib<name>.{so,dll}]
   ↓ 失败 → 拒绝
   ↓
[dlsym: imgcore_plugin_abi_version] → uint32 ver_abi
   ↓
[比较 ver_abi 与主程序支持范围]
   ↓ 不兼容 → 拒绝 + 日志
   ↓
[dlsym: imgcore_register_nodes] → fn ptr
   ↓
[调用 fn(host, register_fn, ctx)]
   ↓ 插件内部 register_fn 注册节点
   ↓
[主程序存入 PluginRegistry: id → PluginOpEntry]
   ↓
[可选调用 imgcore_plugin_init]
   ↓
[加载完成,状态=ready]
```

### 6.2 DAG 评估(Lazy + Smart debounce)

```
[用户拖动滑块(stop t0)]
   ↓
[前端 emit: param_changed(node_id, params)]
   ↓ over IPC → Scheduler.set_param()
   ↓
[Scheduler 收到事件]
   ↓ 把 (node_id, params, t0) 加入 debouncer queue
   ↓ 标记 node_id 及其下游为 dirty
   ↓
[100ms 内无新事件 → 触发 evaluate]
   ↓
[Scheduler 启动后台线程]
   ↓ 计算拓扑序(node_id 及下游)
   ↓ 沿拓扑层遍历
   ↓ 每层内 rayon par_iter(无依赖节点并行)
   ↓ 每节点 process() → 写入 cache
   ↓
[emit: evaluate_done(outputs, took_ms)]
   ↓
[前端 receive → 更新预览图]
```

并行拓扑:
```
层 0:[A, B]    ← 并行(无依赖)
层 1:[C]       ← A、B 完成后启动
层 2:[D, E]    ← C 完成后并行
```

### 6.3 错误聚合与恢复

```
[Scheduler evaluate 启动]
   ↓
[沿拓扑序遍历]
   ↓ 节点 N 失败 → ErrorAggregator 收集
   ↓ 继续执行其他分支(不短路)
   ↓
[DAG evaluate 完成]
   ↓ 检查 ErrorAggregator
   ↓ 若有 errors → emit evaluate_with_errors(errors)
   ↓ 否则 → emit evaluate_done(...)
   ↓
[前端 receive errors → 节点红框 + 上次 good params 回退]
```

### 6.4 撤销 / 重做

```
[用户操作(参数变更/添加/删除/连接)]
   ↓
[Operation 创建 → OperationRecord]
   ↓ push 到 UndoStack
   ↓ 清空 RedoStack
   ↓
[应用 Operation → trigger evaluate]
   ↓
按 Ctrl+Z:
   ↓ pop OperationRecord → 应用反向 → trigger evaluate → push RedoStack

按 Ctrl+Shift+Z:
   ↓ pop RedoStack → reapply
```

### 6.5 取消评估

```
[用户切换图 → emit cancel_evaluation]
   ↓ Scheduler.cancel_pending()
   ↓ CancelToken.is_cancelled()
   ↓
[evaluate 中每 step 前检查 token]
   ↓ cancel → 立即退出当前 layer
   ↓ emit evaluate_cancelled
```

### 6.6 持久化

```
[user click "Save preset"]
   ↓ Graph.export_json()
   ↓ 写 ~/.imgcore/presets/<hash>.json

[user click "Load preset"]
   ↓ 读 JSON
   ↓ Graph.import_json(value)
   ↓ 校验 schema + version
   ↓ 重建节点 + 边
   ↓ trigger evaluate
```

### 6.7 BatchExecutor(SP3 视角,SP1 预留接口)

```
[batch_apply(dag_id, image_ids)]
   ↓
[并行 worker pool]
   ↓ 每图 → 读 → ImageF32 → DAG evaluate → 导出
   ↓ progress: (done, total)
   ↓
[结果聚合: success / failure / skip]
   ↓ emit batch_done(result)
```

### 6.8 PluginContext host API 调用

```
[plugin_op.log(LEVEL_INFO, msg)]
   ↓ → tracing subscriber

[plugin_op.alloc_aligned(size, 64) → ptr]
   ↓ → 内部 Arena/Bump(避免系统调用)

[plugin_op.emit_event(name, payload)]
   ↓ → EventBus 异步广播
```

### 6.9 ImageInspect(histogram)调用

```
[前端 invoke('get_histogram', {node_id, region})]
   ↓
[ImageInspect::histogram(image, bins, channel)]
   ↓ rayon 行 / 列分块统计
   ↓
[返回 {R:[256u32], G:[...], B:[...], Luma:[...]}]
   ↓
[前端 receive → 绘制 histogram widget]
```

### 6.10 预计算缓存

```
[DAG evaluate node N]
   ↓ cache_key = hash(node_id, params, 上游 cache_keys)
   ↓ 命中 → skip process
   ↓
[Cache store: LRU + 内存预算]
   ↓
[参数微变(浮点阈值内)→ 视为相同 cache_key,float32-fuzzy hash(±1e-5)]
```

---

## 7. 完备性深度审视

### 7.1 元数据承载(已补)

| 字段 | 来源 |
|------|------|
| EXIF(全字段 + MakerNote) | kamadak-exif |
| IPTC | ExifTool 解析 |
| XMP | ExifTool 解析 |
| MakerNote | 厂商私有 |
| EditRecord 用户编辑历史 | append-only |
| user_tags / rating / annotations | 用户数据 |
| C2PA placeholder | SP5+ |

承载方式:`Arc<MetaDataBag>` 与 `Arc<ImageF32>` 共享生命周期,Copy-on-Write 语义自然延伸。

### 7.2 其他完备性补足清单(B1-B31)

| ID | 项目 | 状态 |
|----|------|------|
| B1 | ImageF32 增加 orientation / premultiplied_alpha / gain_map | 已采纳 |
| B2 | 新增 imgcore-meta 模块 | 已采纳 |
| B3 | Graph 快照(export_json / import_json / 缓存键 hash) | 已采纳 |
| B4 | Scheduler 取消 / 批量预览 / 实时预览开关 | 已采纳 |
| B5 | HostApiV1 增加 read_global_config + emit_event | 已采纳 |
| B6 | ImageF32 携带 image_id(全局唯一,缓存键) | 已采纳 |
| B7 | ImageInspect 接口(histogram / waveform / pixel sample / region stats) | 已采纳 |
| B8 | Graph 撤销 / 重做栈 | 已采纳 |
| B9 | DAG 状态广播到 UI(事件总线) | 已采纳 |
| B10 | Preset / session 持久化 | 已采纳 |
| B11 | Rect / ROI 抽象 | 已采纳 |
| B12 | Cancel token | 已采纳 |
| B13 | 异步结果 channel(evaluate → UI 通知) | 已采纳 |
| B14 | 算子 thread_safety 契约文档化 | 已采纳 |
| B15 | 优先级调度(UI 预览 vs 后台批量) | 已采纳 |
| B16 | 错误聚合节点 | 已采纳 |
| B17 | DAG validate 完整性检查 | 已采纳 |
| B18 | 重试策略可配置 | 后期(SP5+) |
| B19 | 损坏 DAG 恢复 | 已采纳 |
| B20 | tracing crate 集成 | 已采纳 |
| B21 | 性能 metrics(节点时间 / 内存 / 缓存命中) | 已采纳 |
| B22 | 评估状态监控 watchdog | 已采纳 |
| B23 | 文件句柄 LRU 缓存 | 已采纳 |
| B24 | 内存预算 / 限流(单图最大尺寸) | 已采纳 |
| B25 | Preset 序列化 | 已纳入 B10 |
| B26 | 插件权限模型基础 | 已采纳 |
| B27 | C2PA placeholder 接口 | 后期(SP5+) |
| B28 | Mock 插件 framework | 已采纳 |
| B29 | Fixture framework | 已采纳 |
| B30 | Tauri 桥接接口 | SP3 处理,SP1 预留 |
| B31 | app 启动 / 退出钩子 | 已采纳 |

---

## 8. 测试策略

### 8.1 测试金字塔

```
            ╔══════════════╗
            ║      E2E     ║   ≥ 50 case,系统级场景
            ╠══════════════╣
            ║  Integration  ║   ≥ 30 case,模块协作
            ╠══════════════╣
            ║  Visual Diff  ║   insta 快照对比
            ╠══════════════╣
            ║  Unit Tests   ║   每个 pub API
            ╠══════════════╣
            ║  Benchmarks   ║   criterion
            ╠══════════════╣
            ║  Fuzzing      ║   cargo fuzz,≥ 6 目标
            ╠══════════════╣
            ║  Adversarial  ║   边界值 / ABI 攻击 / 资源耗尽 / 并发竞争
            ╚══════════════╝
```

### 8.2 单元测试

- 每个 `pub` 函数 / 方法 / trait 实现至少 1 个测试
- line coverage ≥ 80%,关键模块 ≥ 90%
- `cargo llvm-cov` 报告门禁

### 8.3 集成测试(`crates/<name>/tests/`)

- DAG 整链路、插件加载、ABI 协商、Schema 校验失败路径
- 持久化往返(export → import → 哈希比对)
- 撤销 / 重做栈、错误聚合

### 8.4 Visual diff(`insta`)

- 每个内置算子在标准 fixture 输入上有 reference PNG
- 算子参数变化时基线可接受像素差 ≤ 1e-4 per channel f32
- baseline 进 git,review 时可视化差异

### 8.5 性能基准(`criterion`)

| 基准项 | 目标 |
|------|------|
| 内置算子 throughput | ≥ 500 MP/s(1080p 单帧) |
| DAG 调度开销 | ≤ 1ms(10 节点层) |
| 插件 dlopen | ≤ 50ms |
| Plugin ABI process 调用 | ≤ 100ns 间接 |
| AlignedVec alloc / free | ≥ 10M ops/s |
| histogram 计算 | ≥ 1 GP/s |

### 8.6 跨平台 CI(GitHub Actions)

- Matrix:Ubuntu 22.04 / Ubuntu 24.04 / Windows Server 2022 / Windows Server 2025
- PR:cargo test + clippy + fmt + bench(no comparison)
- 夜间 cron:完整 criterion 基准对比(base branch regression 即失败)
- vcpkg GitHub Actions cache
- Rust stable

### 8.7 Fixture Framework(`imgcore-test-utils`)

| Fixture | 内容 | 用途 |
|------|------|------|
| `gradient_1920x1080` | 全幅 f32 渐变 | 直方图 / tone curve |
| `color_bars_1920` | SMPTE 彩条 | 色彩饱和度 / 白平衡 |
| `lena_512` | 经典 RGBA | 通用测试 |
| `noise_1920` | 高斯噪声 | 噪声算子 |
| `hdr_2048_high_range` | HDR 高动态 | 32 位浮点 round-trip |
| `raw_sample.dng` | 测试 DNG | RAW 输入(SP1 stub) |
| `tiles_4096x4096` | 大图 | tile + 并行 |

构造器提供程序生成 fixture(gradient / noise / cbars)+ 真实图像引用(< 1MB 进 git,> 1MB 进 Git LFS 或 S3)。

### 8.8 Mock 插件 framework

- 提供 mock 插件 + manifest + .so 路径生成 API
- fail inject 模拟插件错误

### 8.9 属性测试(`proptest`)

- 任意参数 → 算子不 panic
- 任意图像尺寸 → 不 OOM
- 任意 DAG 拓扑(无环 + 端口兼容)→ evaluate 不 panic
- 序列化往返

### 8.10 E2E 测试(≥ 50 case)

#### 类别 1:插件加载 + ABI(8)

1. 示例插件 register 成功 → process 验证
2. 5 个插件并行加载 → 全部 register
3. 损坏 manifest → 拒绝
4. ABI 不兼容 → 拒绝
5. 缺符号("假插件")→ 拒绝
6. 重复 register id → 拒绝第二次
7. 巨型插件(1000 节点)→ 性能验证
8. 卸载插件 → 节点消失 → Arc 清理

#### 类别 2:DAG 完整评估(12)

1. 单节点 round-trip
2. 10 节点完整链路 → golden match
3. 非默认参数的所有内置算子 → match
4. 5 插件串接 → match
5. 分支 DAG(A 上游支持两个下游)→ cache hit
6. 钻石 DAG(A → B,C → D)→ 拓扑序正确
7. 环检测
8. 4096×4096 大图 → OOM-safe
9. 极端小图(1×1, 2×2)
10. 极大 stride(64KB)→ 不 OOB
11. GRAY / RGB / RGBA 多通道
12. 彩色 → 灰度 → 彩色 round-trip

#### 类别 3:错误流(10)

1. N 失败 → 错误聚合 → 其他分支继续
2. N panic → 主程序不崩溃
3. 插件 process 错误码 → failed
4. ABI 不兼容 → 已加载不受影响
5. Schema 校验失败 → 上次 good params 回退
6. 文件不存在 → IOError 上报
7. ICC 损坏 → 拒绝,降级
8. DAG 含环 → 拒绝
9. 不兼容端口连接 → 拒绝
10. 同时 100 节点失败 → errors 全收到

#### 类别 4:并发与时序(8)

1. 100 并发 evaluate 同 DAG → 结果一致
2. 评估中途 cancel → 状态可恢复
3. 评估中途修改图 → 旧完成,新启动
4. 同节点两线程同时 evaluate → 一完成,另一等
5. Arc CoW N 持有者并发 read → 无 race
6. DAG evaluate 中 dirty → cache 正确
7. 全局 metrics 1000 次 evaluate 正确
8. tracing 输出不交叉

#### 类别 5:撤销 / 重做 + 持久化(7)

1. 操作 100 步 → 撤销 50 → 重做 50 → 与初始一致
2. export → 清内存 → import → re-evaluate → 一致
3. preset 写盘 → 重启主程序 → 读 → 重建 → 评估一致
4. 多窗口共享 DAG → 撤销不影响其他
5. EditRecord append-only
6. 版本不匹配 → 迁移或拒绝
7. 重做栈在新操作时清空

#### 类别 6:统计(5)

1. histogram 与参考算法一致
2. waveform byte-equal
3. pixel sample 边缘 / 中心 / 角
4. region stats ROI 内 / 外
5. NaN 输入不 panic → 空 stats

### 8.11 失效对抗测试

#### Fuzzing(`cargo fuzz`,≥ 6 目标,每目标 ≥ 1M 次无新 crash)

- JSON Schema 解析器
- manifest.json 解析器
- DAG export_json / import_json
- Plugin ABI 参数解析
- PluginNodeDescriptor FFI 解析
- Image 序列化(若实施)

#### 边界值

零尺寸 / 单像素 / 极端大尺寸 / 极大 stride / 缺 ICC / ICC 损坏 / 缺 alpha / 非法 channels / slider 超界 / NaN / Inf / 非 ASCII / unicode id / 嵌套极深 schema

#### 资源耗尽

故意分配 GB / 10000 文件句柄 / 嵌套爆栈 / process 死循环 / evaluate 死循环

#### ABI 边界攻击(≥ 11 case)

Schema 不匹配 / 乱指针 / 越界写 / 顺序错乱 / 重复 unregister / 冲突 id / ABI 超界 / 缺符号 / NULL 句柄 / set_params NULL / 写只读

#### 并发竞争(thread-san, MIRI)

- 多线程同时 evaluate
- 同时修改同一节点参数
- Arc CoW N read
- plugin 多线程 process
- DAG evaluate 中修改
- hash collision
- 撤销栈多线程

#### 错误注入(fail inject)

- I/O 错误码全分类(ENOENT / EACCES / EIO / ENOMEM / EFBIG / ENOSPC)
- OOM 注入
- mock plugin 不合规
- 顺序错乱(create → destroy,set_params 在 destroy 后)

#### 安全边界

- 拒绝读主进程目录外
- 拒绝 fork 炸弹
- 拒绝 deadlock / livelock
- 插件代码段只读
- ABI 函数指针 NULL 检查

---

## 9. 验收标准

SP1 完成必须**全部满足**(18 项检查全部 ✅):

1. **代码覆盖**:所有 `pub` API 有单元测试,line coverage ≥ 80%(关键模块 ≥ 90%)
2. **E2E**:≥ 50 case 通过(8.10 分类)
3. **集成**:≥ 30 case 通过
4. **Visual diff**:baseline 完整,每次 PR 自动对比
5. **Benchmarks**:criterion 跑通,基线锁定
6. **CI**:GitHub Actions matrix(Linux + Windows)cargo test 全绿
7. **API 文档**:docs.rs 公共 API 全文档化
8. **示例插件**:≥ 3 个能加载并跑通示例 DAG
9. **插件手册**:完整覆盖全部 ABI 入口 / 生命周期 / 自定义 widget
10. **Bench regression**:夜间 CI 检测回归
11. **Lint 守门**:`cargo clippy --all-targets -- -D warnings` 全绿
12. **Format**:`cargo fmt --check` 全绿
13. **Audit**:`cargo audit` 无 high-severity
14. **Fuzzing**:≥ 6 目标,每目标 ≥ 1M 次无新 crash
15. **Sanitizers**:AddressSan + ThreadSan + MIRI 全绿
16. **性能基准**:满足 8.5 表(内置算子 ≥ 500 MP/s 等)
17. **跨平台依赖**:vcpkg + cargo-vcpkg 在 Linux + Windows 都跑通
18. **C 库静态链接**:lcms2 在 Linux + Windows 都静态链接工作

---

## 10. 工作量与时间线

### 10.1 工作量

| 模块 | LOC |
|------|------|
| `imgcore-buffer` | 600 |
| `imgcore-meta` | 600 |
| `imgcore-ops-sdk` | 600 |
| `imgcore-ops-builtin` | 900 |
| `imgcore-dag` | 1500 |
| `imgcore-plugin` | 1500 |
| `imgcore-schema` | 600 |
| `imgcore-gpu` | 200 |
| `imgcore-test-utils` | 400 |
| tests(unit + integration + E2E + visual + bench + fuzz) | 1500 |
| docs(公共 + 插件作者手册) | 500 |
| CI(GitHub Actions matrix) | 200 |
| example plugins(3-5) | 500 |
| **SP1 总 LOC** | **~9600** |

### 10.2 时间线

| 阶段 | 内容 | 估计 |
|------|------|------|
| M1.1 | buffer + ops-sdk 骨架 | 2 周 |
| M1.2 | 10 内置算子 | 2 周 |
| M1.3 | plugin ABI + manifest + loader | 2 周 |
| M1.4 | DAG + scheduler + smart debounce | 2 周 |
| M1.5 | meta + persistence + undo/redo | 1.5 周 |
| M1.6 | tests + fuzz + E2E + CI | 2 周 |
| M1.7 | docs + manual + examples | 1 周 |
| M1.8 | 跨平台测试 + 调试 | 1.5 周 |
| **SP1 M1 合计** | | **~14 周(单开发)** 或 **~7 周(2 人)** |

---

## 11. 风险与缓解

| 风险 | 等级 | 缓解 |
|------|------|------|
| lcms2 vcpkg Windows 编译失败 | 中 | 备用 fallback:改用 `lcms2-rs` 直链动态库 |
| JSON Schema 校验与 Rust 类型同步维护负担 | 中 | 用 `schemars` 自动生成 |
| 10 算子的 SIMD 优化耗时 | 中 | 优先正确性,SIMD v1 后迭代 |
| fuzzing 发现 ABI 漏洞 | 低-中 | 立即修复 + 转 regression test |
| AddressSan / ThreadSan 发现 race | 中 | 优先修,严重时改架构 |
| petgraph 多线程踩坑 | 低 | `Arc<RwLock<Graph>>` + API 强制 |
| 跨平台 test 偶发失败 | 低 | 区分依赖平台测试 |
| Plugin ABI v1 后期发现设计漏洞 | 中 | 准备 v1→v2 迁移文档 |

---

## 12. 附录:SP1 → SP2/3/4 接口边界

### 12.1 SP1 → SP2

| SP1 提供的接口 | SP2 实现的接口 |
|------|------|
| ImageF32 | 全文件→ImageF32 读取 |
| ImageInspect | 与 SP1 直接共享 |
| IccProfile(stub) | 扩展为完整 ICC 色彩管理 |
| MetaDataBag 序列化(baseline) | 接 EXIF/IPTC/XMP 写入 |
| ImageFileReader trait(在 SP1 中定义) | LibRaw / libjxl / libavif / libheif 各 reader |
| ImageFileWriter trait | 同样各 writer |
| color_space 算子(基础 lcms2 包装) | 扩展到完整 ICC 矩阵与色域映射 |

### 12.2 SP1 → SP3

| SP1 提供的接口 | SP3 实现的接口 |
|------|------|
| BatchExecutor(接口契约已定) | Tauri 后端 + 文件级 rayon + 分组 |
| DAG 导入 / 导出 JSON | 持久化(preset / session) |
| PluginContext host API | Tauri 命令 + 事件桥 |
| tracing 集成 | 对 Tauri 友好 |
| 文件句柄 LRU | 后台 worker 池 |

### 12.3 SP1 → SP4

| SP1 提供的接口 | SP4 实现的接口 |
|------|------|
| Schema → UI 自动生成(JSON Schema) | react-jsonschema-form / rjsf |
| DAG JSON | Web 节点编辑器(Rete.js / ReactFlow / Three.js) |
| ImageInspect UI | histogram / waveform widget |
| ImageF32 WGSL 描述符 | GPU 纹理上传 |
| EventBus 状态广播 | React 状态同步 |

### 12.4 不在 SP1 中(SP5+)

| 项 | 时间 |
|---|---|
| C2PA / 数字签名 | SP5+ |
| GPU 编译算子到 shader | SP5+ |
| 多窗口 / 远程会话 | SP5+ |
| 分布式评估 | SP5+ |

---

## 13. 附录:DIY vs Crate 调研对比

### 13.1 用 crate(SP1 友好)

| 项目 | 用什么 |
|------|------|
| 行对齐分配 | `aligned_vec` |
| JSON Schema 校验 | `jsonschema` |
| JSON Schema 生成 | `schemars` |
| DAG 表示 | `petgraph` |
| 算子内并行 | `rayon` |
| 视觉差异快照 | `insta` |
| 性能基准 | `criterion` |
| ICC 色彩 | lcms2(C 库 via vcpkg)+ `lcms2-rs` |
| EXIF | `kamadak-exif` |
| GPU(可选) | `wgpu` |
| tracing | `tracing` |

### 13.2 真正 DIY(无现成可用)

| 项目 | 原因 |
|------|------|
| **ImageF32 结构 + Arc CoW** | 业界没有"Interleaved RGBA f32 + 行对齐 + ICC tag + ColorSpaceTag + orientation + premultiplied + gain_map + MetaDataBag"组合 |
| **10 个内置算子** | 没有"纯 Rust 32 位浮点 Interleaved SIMD"库覆盖 |
| **插件 ABI 整套** | 无现成公开方案 |
| **DAG 调度(拓扑 + 缓存 + 无效化传播 + debounce + cancel + 批量 + 撤销)** | 是核心调度逻辑,无现成 |
| **PluginContext host API** | ABI 设计一部分 |
| **MetaDataBag** | 业界没有统一 bag,各家独立 |
| **自定义 widget hook**(curve / MaskHLS / lensfun) | 主程序→插件回调 |
| **错误聚合节点** | 业界各家不同 |
| **EventBus** | 各家自实现 |
| **Preset / session 持久化** | 各家独立 |

### 13.3 业界对照(为何 SP1 选择这条路径)

| 软件 | 内置核心算子 | 插件可实现 | SP1 对照 |
|------|--------|--------|--------|
| Darktable | ~50 模块 | 基本无 | SP1 内置 10 + ~40 trait 空契约 |
| RawTherapee | ~60+ 模块 | 仅"编辑面板"扩展 | 同上 |
| Lightroom | ~30 模块 | 仅 preset / LUT | 同上 |
| g'MIC | 极薄核心 | 300+ 第三方滤镜 | SP1 较薄 |
| PhotoFlow | 内置 + 插件混合 | ✓ | SP1 接近 |

---

## 14. 附录:术语表

| 术语 | 含义 |
|------|------|
| **ImageF32** | 32 位浮点 RGBA / RGB / mono 图像对象 |
| **DAG** | Directed Acyclic Graph,节点编辑器底层结构 |
| **ImageOp** | 算子节点 trait |
| **Lazy 评估** | 仅在被需求时计算(下游有需求) |
| **Smart debounce** | 滑块停止 100ms 后重算 / 按钮立即 / 曲线 50ms |
| **ABI 版本协商** | 插件导出 `imgcore_plugin_abi_version`,主程序读出对比 |
| **MetaDataBag** | 图像元数据集合(EXIF / IPTC / XMP / MakerNote / EditRecord / 用户数据) |
| **EditRecord** | 用户编辑历史的不可变记录(append-only) |
| **Cancel Token** | 用户中止评估的共享标志 |
| **Event Bus** | 系统状态变化广播总线 |
| **HostApiV1** | 主程序提供给插件的系统服务接口 |
| **Custom Widget** | 插件提供的自定义 UI widget(curve / MaskHLS 等) |
| **Preset** | 可复用的 DAG + 参数快照 |
| **ImageInspect** | 图像统计(histogram / waveform / pixel sample / region stats) |
| **PluginContext** | 插件内部上下文的 trait / API 集合 |
| **EditRecord append-only** | 编辑历史不可修改,只能追加 |
| **Worker Pool** | rayon 后台线程池,负责批量处理 |
| **CoW** | Copy-on-Write,Arc 引用计数语义 |
| **tile** | 大图分块,逐块并行处理 |
| **vcpkg** | 微软跨平台 C/C++ 包管理器 |
| **cargo-vcpkg** | 让 vcpkg 库在 Rust 中可用的工具 |
| **MIRI** | Rust 中级中间表示解释器,检测未定义行为 |
| **ASAN / TSAN** | AddressSanitizer / ThreadSanitizer,内存 / 线程错误检测 |

---

## 文档元信息

- **状态**: 已批准(2026-07-19 brainstorming session)
- **下一步**: 用户审查本 spec → 调用 writing-plans skill 创建实现计划
- **关联 spec**: 后续 SP2(格式 I/O)/ SP3(Tauri 后端)/ SP4(Web 前端)
- **代码位置**(待创建): `/home/gmw/Code/PhotoPipeline/`
