# 后端设计

imgcore 后端由 15 个 Rust crate 组成，覆盖从底层像素操作到上层 Tauri 命令的完整栈。

## Crate 总览

```
crates/
├── imgcore-buffer       # 图像缓存与像素数据
├── imgcore-color        # 色彩空间与转换
├── imgcore-dag          # DAG 图引擎
├── imgcore-gps          # GPS 数据解析
├── imgcore-io           # 文件格式编解码
├── imgcore-meta         # EXIF/XMP 元数据
├── imgcore-ops-builtin  # 内置图像操作算子
├── imgcore-ops-sdk      # 算子开发 SDK
├── imgcore-plugin       # 插件加载与管理
├── imgcore-schema       # 参数模式系统
├── imgcore-state        # 应用状态管理
├── imgcore-tasks        # 批处理任务调度
├── imgcore-test-utils   # 测试工具库
├── imgcore-thumb        # 缩略图生成
└── imgcore-tui          # Tauri 桌面壳
```

## 章节概览

| 章节 | 对应 Crate | 内容 |
|------|-----------|------|
| [图像缓存](./buffer) | imgcore-buffer | 像素数据表示、内存管理 |
| [色彩管理](./color) | imgcore-color | 色彩空间、色域映射 |
| [DAG 引擎](./dag-engine) | imgcore-dag | 节点图执行引擎 |
| [文件 I/O](./io) | imgcore-io | RAW/JPEG/PNG/TIFF 编解码 |
| [元数据](./meta) | imgcore-meta, imgcore-gps | EXIF/XMP/GPS 处理 |
| [模式系统](./schema) | imgcore-schema | 参数声明、序列化、JSON Schema |
| [操作算子](./ops) | imgcore-ops-builtin, imgcore-ops-sdk | 10+ 内置算子架构 |
| [插件系统](./plugin) | imgcore-plugin | 插件加载、隔离、生命周期 |
| [状态管理](./state) | imgcore-state | 设置、文件库、应用持久化 |
| [批处理调度](./tasks) | imgcore-tasks | 任务队列、并行执行、进度报告 |
| [缩略图引擎](./thumb) | imgcore-thumb | LRU 缓存、异步生成 |
| [Tauri 后端](./tauri) | imgcore-tui | 56 个命令 (v2 API)、事件系统；另有旧版 TUI 键盘命令（v1，详见文档内说明） |

---

*每个章节包含 crate 的职责说明、内部架构、关键数据流和设计理由。*
