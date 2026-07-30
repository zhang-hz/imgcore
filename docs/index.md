---
layout: home

hero:
  name: imgcore
  text: 专业摄影师图像处理平台
  tagline: 对标 Darktable / RAW Therapee 的开源图像处理管线引擎
  actions:
    - theme: brand
      text: 快速开始
      link: /guide/quickstart
    - theme: alt
      text: 架构概览
      link: /architecture/
    - theme: alt
      text: GitHub
      link: https://github.com/gmweinberg/PhotoPipeline

features:
  - icon: 🎨
    title: 全功能图像处理管线
    details: 基于 DAG 节点图的可视化编辑方式，支持 10+ 内置算子，从调色到裁剪的全流程无损编辑。
  - icon: ⚡
    title: 硬件加速批处理
    details: 多线程并行调度引擎，支持大批量 RAW 照片的自动处理。队列管理、进度监控、错误恢复一体化。
  - icon: 🔌
    title: 插件系统
    details: 声明式参数 Schema + Rust 算子 SDK。无需修改核心代码即可扩展新的图像处理算子。
  - icon: 🖥️
    title: 现代桌面体验
    details: Tauri 2 + React + Fluent UI，原生性能与 Web 灵活性的结合。支持 Override 四级覆盖系统。
  - icon: 🧪
    title: 军工级质量保障
    details: 42 个 E2E 测试、6 路实时 Watchdog 守护引擎、133 个降级检测点。降级即错误。
  - icon: 📖
    title: 全量文档
    details: 用户指南 + 架构设计 + 开发手册 + 插件教程 + 测试设计，教科书级覆盖。

---
