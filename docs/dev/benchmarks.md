# 性能基线

> 最后更新：2026-08-01（T8 回归验证：dag_eval_10_nodes 首次完整复跑 + bundle 复测）
> 环境：Linux x86_64
> 相关主题：[术语表](../guide/glossary.md) · [路径指纹验收清单](verification.md)

## Rust 后端基准

基准命令：`cargo bench`

> 注：完整基准运行耗时较长；本页记录最近一次可复现运行结果。**io/ops 两组基准本次未复跑**（标注 pending，勿当作已测量值）。

可用基准（`benches/`，Cargo.toml 中 `[[bench]]` 声明）：

| 基准文件 | 基准项 | 说明 | 状态 |
|----------|--------|------|------|
| `dag_bench` | `dag_eval_2_nodes` | 2 节点图构建 + 拓扑排序（不含图像处理） | 未复跑（pending） |
| `dag_bench` | `dag_eval_10_nodes` | 10 节点链（输入 + 9 个算子）全量 `evaluate_graph` 求值，含脏标记与缓存 | **2026-08-01 复跑：70.899–73.728 ms** |
| `io_bench` | `decode_jpeg_std` | JPEG 解码（StdImageReader，依赖 `tests/fixtures/sample.jpg`，缺失时 panic） | 未复跑（pending） |
| `builtin_ops_bench` | `exposure_1920x1080_{safe,scalar,sse}` | 曝光算子三种路径 | 未复跑（pending） |
| `builtin_ops_bench` | `levels_1920x1080_{safe,scalar}` | 色阶算子 | 未复跑（pending） |
| `builtin_ops_bench` | `contrast_1920x1080_{safe,scalar}` | 对比度算子 | 未复跑（pending） |
| `builtin_ops_bench` | `tone_curve_1920x1080_safe` | 色调曲线算子 | 未复跑（pending） |

### dag_eval_10_nodes（2026-08-01 复跑）

命令：`cargo bench --bench dag_bench -- dag_eval_10_nodes`（release，Criterion）

```
dag_eval_10_nodes       time:   [70.899 ms 72.299 ms 73.728 ms]
```

- 此前状态：2026-07-31 仅 `cargo bench --no-run` 编译通过（完整结果未记录）——**本次为首个可复现数值基线**，无历史数值可比对退化；规格 G14（三组基准可复现且不退化）中的 dag 组已建立，io/ops 两组待复跑。
- 执行引擎路径：`build_graph_from_persisted`（PersistedNode → DAG 构建，disabled 节点记 `node_skipped`，兼容 `builtin:*` 别名经 `resolve_op_id`）→ `execute_built_graph`（f32 域求值，脏标记 + 节点缓存）。真实执行链日志：`evaluate_start → op_process×N → evaluate_done`。
- 注意：该基准仅覆盖图求值本身（不含图像处理与 I/O）；批处理/预览全链路时延以 E2E 指纹链（`decode_done → … → write_done → preview_rendered`）观测。

## 前端 bundle

构建命令：`cd frontend && npm run build`（Vite 5，route-level code splitting，`App.tsx` 中三个路由视图使用 `React.lazy` + `Suspense` 按需加载）。

2026-08-01 复测（T8）：

| Chunk | 大小 | gzip |
|-------|------|------|
| index.html | 0.47 kB | 0.30 kB |
| index-*.css | 3.78 kB | 1.39 kB |
| DevelopView-*.css | 15.87 kB | 2.67 kB |
| vendor-react-*.js | 0.04 kB | 0.06 kB |
| vendor-flow-*.js | 198.77 kB | 64.84 kB |
| index-*.js（主 chunk） | 541.72 kB | 155.92 kB |
| LibraryView-*.js（懒加载） | 8.55 kB | 3.09 kB |
| DevelopView-*.js（懒加载） | 98.19 kB | 27.36 kB |
| BatchView-*.js（懒加载） | 20.03 kB | 5.39 kB |
| FilmstripPanel-*.js（懒加载） | 21.98 kB | 6.90 kB |
| Spinner-*.js（懒加载） | 11.76 kB | 3.61 kB |

对比（如实记录）：

- 2026-07-31 基线主 chunk 538.59 kB（gzip 154.95 kB）→ 2026-08-01 主 chunk 541.72 kB（gzip 155.92 kB），**+3.13 kB（+0.58%）**——T8 不视为回归（无对应依赖变更，属常规波动范围），但记录在案；代码分割前主 chunk 为 **694.99 kB**（gzip 192.52 kB）。
- DevelopView/BatchView 懒加载 chunk 各有小幅增长（+0.30 / +0.59 kB），其余不变。

## 目标对比

| 指标 | 当前 | 目标 |
|------|------|------|
| 主 chunk | 541.72 kB（gzip 155.92 kB） | < 500 kB |
| 首屏加载 | 未实测（Tauri 桌面端，待打包后测量） | < 2s |

> 主 chunk 仍未达 < 500 kB 目标：剩余体积主要来自 store、编辑器与通用组件，可进一步拆分（如编辑器子模块、插件浏览器等）。

## 复现方式
1. `cargo bench` — Rust 算子/DAG 基准（单跑 dag：`cargo bench --bench dag_bench -- dag_eval_10_nodes`）
2. `cd frontend && npm run build` — 记录 bundle 输出
