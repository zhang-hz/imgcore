# 前端设计

imgcore 前端是基于 React 19 + TypeScript 的桌面 GUI，运行在 Tauri 2 WebView 进程中。

> **2026-07-26 全面重新设计完成。** 基于 Fluent 2 深色主题，覆盖 10 个核心模块。

---

## 设计文档

| # | 模块 | 说明 | 文档 |
|---|------|------|:----:|
| 1 | **布局总览** | 三模式布局规格、设计令牌、交互规范 | [📄](2026-07-26-photopipeline-layout-design.md) |
| 2 | **TitleBar** | 应用标题栏、模式切换、后端连接状态 | [📄](2026-07-26-titlebar-design.md) |
| 3 | **StatusBar** | 底部三段式状态信息栏 | [📄](2026-07-26-statusbar-design.md) |
| 4 | **Filmstrip** | 缩略图面板、ImageCard、GroupChips | [📄](2026-07-26-filmstrip-design.md) |
| 5 | **PluginBrowser** | 插件浏览器、搜索/拖放、14 内置插件 | [📄](2026-07-26-pluginbrowser-design.md) |
| 6 | **DAG Editor** | 管线编辑器、节点/边/MiniMap/工具栏 | [📄](2026-07-26-dag-editor-design.md) |
| 7 | **ParameterPanel** | 参数面板、ContextBar、OverrideDot、Expression | [📄](2026-07-26-parameter-panel-design.md) |
| 8 | **Batch Components** | 队列、进度统计、批处理参数 | [📄](2026-07-26-batch-components-design.md) |
| 9 | **Settings Dialog** | 设置对话框、4 选项卡、表单布局 | [📄](2026-07-26-settings-dialog-design.md) |
| 10 | **Preview Canvas** | 图像预览、对比切换、缩放/平移 | [📄](2026-07-26-preview-canvas-design.md) |

## 可视化渲染

| 模块 | 截图 | 交互 HTML |
|------|:----:|:---------:|
| 布局总览 | ![layout](screenshots/layout-final.png) | [HTML](mockups/layout-final.html) |
| TitleBar | ![titlebar](screenshots/titlebar.png) | [HTML](mockups/titlebar.html) |
| StatusBar | ![statusbar](screenshots/statusbar.png) | [HTML](mockups/statusbar.html) |
| Filmstrip | ![filmstrip](screenshots/filmstrip.png) | [HTML](mockups/filmstrip.html) |
| PluginBrowser | ![plugin-browser](screenshots/plugin-browser.png) | [HTML](mockups/plugin-browser.html) |
| DAG Editor | ![dag-editor](screenshots/dag-editor.png) | [HTML](mockups/dag-editor.html) |
| ParameterPanel | ![parameter-panel](screenshots/parameter-panel.png) | [HTML](mockups/parameter-panel.html) |
| Batch Components | ![batch](screenshots/batch-components.png) | [HTML](mockups/batch-components.html) |
| Settings Dialog | ![settings](screenshots/settings-dialog.png) | [HTML](mockups/settings-dialog.html) |
| Preview Canvas | ![preview](screenshots/preview-canvas.png) | [HTML](mockups/preview-canvas.html) |
| 工作流模式 | ![workflow](screenshots/workflow-modes.png) | [HTML](mockups/workflow-modes.html) |

## 设计系统

### 色板

```css
--neutralBg1: #141414;   /* 根容器、TitleBar、StatusBar */
--neutralBg2: #1f1f1f;   /* 面板、卡片表面 */
--neutralBg3: #292929;   /* 弹窗、列表项、悬停 */
--neutralBg4: #333333;   /* 输入框、高亮悬停 */
--neutralStroke1: #383838;  /* 面板边框 */
--neutralStroke2: #4a4a4a;  /* 组件边框 */
--neutralFg1: #f5f5f5; /* 主文字 */
--neutralFg2: #adadad; /* 次要文字 */
--neutralFg3: #6e6e6e; /* 辅助文字/占位符 */
--neutralFg4: #505050; /* 禁用文字/标签 */
--brandFg1:  #479ef5;  /* 品牌/主题蓝 */
--successFg: #54b054;  /* 成功 */
--dangerFg:  #d13447;  /* 危险/错误 */
--warningFg: #d59900;  /* 警告 */
```

### 关键数字

| 指标 | 数量 |
|------|------|
| 视图模式 | 3 种 (Library / Develop / Batch) |
| 核心组件 | ~70 个 |
| 内置插件 | 14 个 |
| 覆盖层级 | 4 级 (All / Template / Group / Image) |
| 快捷键 | 10+ 个 |
| 面板圆角 | 12px / 8px / 4px / 2px 四级 |

---

*设计文档版本 2.0 · Fluent 2 Deep Theme · 2026-07-26*
