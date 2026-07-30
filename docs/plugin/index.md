# 插件指南

本指南面向希望为 imgcore 编写图像处理算子的开发者。无论你是想添加一个新的滤镜、调整工具，还是集成第三方的处理库，这里都有完整的指引。

## 章节概览

| 章节 | 内容 |
|------|------|
| [插件架构](./architecture) | 加载机制、隔离模型、生命周期 |
| [算子 SDK](./ops-sdk) | imgcore-ops-sdk 的 API 与使用方法 |
| [编写第一个算子](./tutorial) | 从零到一的完整教程 |
| [参数声明](./schema-definition) | Schema 定义与 14 种 Widget |
| [清单与打包](./manifest) | plugin.toml、分发与安装 |

## 插件开发路线

1. 阅读[插件架构](./architecture)了解系统设计
2. 查看[算子 SDK](./ops-sdk)了解可用 API
3. 跟随[教程](./tutorial)编写第一个算子
4. 使用[参数声明](./schema-definition)定义 UI 控件
5. 通过[清单与打包](./manifest)分发你的插件

---

*插件系统仍在演进中。API 可能会在正式版前发生变更。*
