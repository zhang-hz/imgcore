# 性能基线

> 最后更新：2026-07-31
> 环境：Linux x86_64
> 相关主题：[术语表](../guide/glossary.md)

## Rust 后端基准

基准命令：`cargo bench`

> 注：完整基准运行耗时较长；本页记录最近一次可复现运行结果。

可用基准（`benches/`，Cargo.toml 中 `[[bench]]` 声明）：

| 基准文件 | 基准项 | 说明 |
|----------|--------|------|
| `dag_bench` | `dag_eval_2_nodes` | 2 节点图构建 + 拓扑排序（不含图像处理） |
| `dag_bench` | `dag_eval_10_nodes` | 10 节点链（输入 + 9 个算子）全量 `evaluate_graph` 求值，含脏标记与缓存 |
| `io_bench` | `decode_jpeg_std` | JPEG 解码（StdImageReader，依赖 `tests/fixtures/sample.jpg`，缺失时 panic） |
| `builtin_ops_bench` | `exposure_1920x1080_{safe,scalar,sse}` | 曝光算子三种路径 |
| `builtin_ops_bench` | `levels_1920x1080_{safe,scalar}` | 色阶算子 |
| `builtin_ops_bench` | `contrast_1920x1080_{safe,scalar}` | 对比度算子 |
| `builtin_ops_bench` | `tone_curve_1920x1080_safe` | 色调曲线算子 |

最近验证：2026-07-31 `cargo bench --no-run` 编译通过（完整运行结果待记录）。

## 前端 bundle

构建命令：`cd frontend && npm run build`（Vite 5，route-level code splitting，`App.tsx` 中三个路由视图使用 `React.lazy` + `Suspense` 按需加载）。

| Chunk | 大小 | gzip |
|-------|------|------|
| index.html | 0.47 kB | 0.30 kB |
| index-*.css | 3.78 kB | 1.39 kB |
| DevelopView-*.css | 15.87 kB | 2.67 kB |
| vendor-react-*.js | 0.04 kB | 0.06 kB |
| vendor-flow-*.js | 198.77 kB | 64.84 kB |
| index-*.js（主 chunk） | 538.59 kB | 154.95 kB |
| LibraryView-*.js（懒加载） | 8.55 kB | 3.09 kB |
| DevelopView-*.js（懒加载） | 97.89 kB | 27.15 kB |
| BatchView-*.js（懒加载） | 19.44 kB | 5.29 kB |
| FilmstripPanel-*.js（懒加载） | 21.98 kB | 6.90 kB |
| Spinner-*.js（懒加载） | 11.76 kB | 3.61 kB |

对比：代码分割前主 chunk 为 **694.99 kB**（gzip 192.52 kB）且无懒加载分包；分割后主 chunk 降至 **538.59 kB**（gzip 154.95 kB），路由视图按需加载，首屏仅需主 chunk + 当前路由的 chunk。

## 目标对比

| 指标 | 当前 | 目标 |
|------|------|------|
| 主 chunk | 538.59 kB（gzip 154.95 kB） | < 500 kB |
| 首屏加载 | 未实测（Tauri 桌面端，待打包后测量） | < 2s |

> 主 chunk 仍未达 < 500 kB 目标：剩余体积主要来自 store、编辑器与通用组件，可进一步拆分（如编辑器子模块、插件浏览器等）。

## 复现方式
1. `cargo bench` — Rust 算子/DAG 基准
2. `cd frontend && npm run build` — 记录 bundle 输出
