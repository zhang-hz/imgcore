# 开发指南

本指南面向 imgcore 的贡献者和核心开发者。涵盖从环境搭建到 CI/CD 的全链路开发实践。

## 章节概览

| 章节 | 内容 |
|------|------|
| [环境搭建](./setup) | Rust/Node/vcpkg 版本要求、平台兼容性 |
| [脚本体系](./scripts) | dev/check/test/clean/release 脚本 |
| [开发工作流](./workflow) | 日常开发循环、分支策略 |
| [CI/CD 管道](./ci-cd) | 7 个 GitHub Actions Workflow |
| [日志系统](./logging) | tracing 结构化日志、前端日志 |
| [代码规范](./conventions) | 命名、提交信息、Review 流程 |

## 快速开始

```bash
# 克隆仓库
git clone https://github.com/gmweinberg/PhotoPipeline
cd PhotoPipeline

# 安装 cargo-make
cargo install cargo-make

# 启动开发模式
cargo make dev
```

---

*我们欢迎所有形式的贡献。提交 PR 前请确保通过 `cargo make check` 全量检查。*
