import { defineConfig } from 'vitepress'

export default defineConfig({
  title: 'imgcore',
  description: '专业摄影师图像处理平台 — 架构、开发与使用指南',
  lang: 'zh-CN',

  head: [
    ['link', { rel: 'icon', href: '/favicon.ico' }],
  ],

  themeConfig: {
    logo: '/logo.svg',
    siteTitle: 'imgcore',

    search: {
      provider: 'local',
      options: {
        locales: {
          zh: {
            translations: {
              button: { buttonText: '搜索', buttonAriaLabel: '搜索文档' },
              modal: { noResultsText: '未找到结果', resetButtonTitle: '清除搜索条件' },
            },
          },
        },
      },
    },

    nav: [
      { text: '首页', link: '/' },
      { text: '用户指南', link: '/guide/' },
      { text: '架构设计', link: '/architecture/' },
      { text: '后端设计', link: '/backend/' },
      { text: '前端设计', link: '/frontend/' },
      { text: '插件指南', link: '/plugin/' },
      { text: '开发指南', link: '/dev/' },
      { text: '测试设计', link: '/testing/' },
      { text: 'API 参考', link: '/api/imgcore-api-reference' },
    ],

    sidebar: {
      '/api/': [
        {
          text: 'API 参考',
          items: [
            { text: '概述', link: '/api/imgcore-api-reference' },
            { text: 'files. — 文件管理', link: '/api/imgcore-api-reference#61-files--文件管理10-个命令' },
            { text: 'operators. — 算子/插件', link: '/api/imgcore-api-reference#62-operators--算子插件3-个命令' },
            { text: 'pipeline. — DAG 管线', link: '/api/imgcore-api-reference#63-pipeline--dag-管线16-个命令' },
            { text: 'groups. — 文件分组', link: '/api/imgcore-api-reference#64-groups--文件分组7-个命令' },
            { text: 'presets. — 管线预设', link: '/api/imgcore-api-reference#65-presets--管线预设3-个命令' },
            { text: 'batch. — 批处理', link: '/api/imgcore-api-reference#66-batch--批处理7-个命令' },
            { text: 'preview. — 图像预览', link: '/api/imgcore-api-reference#67-preview--图像预览3-个命令' },
            { text: 'settings. — 应用设置', link: '/api/imgcore-api-reference#68-settings--应用设置2-个命令' },
            { text: 'system. — 系统状态', link: '/api/imgcore-api-reference#69-system--系统状态4-个命令' },
            { text: '事件参考', link: '/api/imgcore-api-reference#5-事件参考' },
            { text: '错误处理', link: '/api/imgcore-api-reference#4-错误处理' },
          ],
        },
      ],
      '/guide/': [
        {
          text: '用户指南',
          items: [
            { text: '概览', link: '/guide/' },
            { text: '快速开始', link: '/guide/quickstart' },
            { text: '界面导览', link: '/guide/interface' },
            { text: '管线编辑', link: '/guide/pipeline-editing' },
            { text: '文件管理', link: '/guide/file-management' },
            { text: '预览与对比', link: '/guide/preview' },
            { text: '批处理', link: '/guide/batch-processing' },
            { text: '四级覆盖系统', link: '/guide/override-system' },
            { text: '设置与快捷键', link: '/guide/settings' },
          ],
        },
      ],
      '/architecture/': [
        {
          text: '架构设计',
          items: [
            { text: '总体架构', link: '/architecture/' },
            { text: '三层进程架构', link: '/architecture/overview' },
            { text: '数据流', link: '/architecture/data-flow' },
            { text: '依赖关系', link: '/architecture/dependency-graph' },
            { text: '设计决策', link: '/architecture/decisions' },
          ],
        },
      ],
      '/backend/': [
        {
          text: '后端设计',
          items: [
            { text: 'Crate 概览', link: '/backend/' },
            { text: '图像缓存 (Buffer)', link: '/backend/buffer' },
            { text: '色彩管理 (Color)', link: '/backend/color' },
            { text: 'DAG 引擎 (Dag)', link: '/backend/dag-engine' },
            { text: '文件 I/O (IO)', link: '/backend/io' },
            { text: '元数据 (Meta/GPS)', link: '/backend/meta' },
            { text: '模式系统 (Schema)', link: '/backend/schema' },
            { text: '操作算子 (Ops)', link: '/backend/ops' },
            { text: '插件系统 (Plugin)', link: '/backend/plugin' },
            { text: '状态管理 (State)', link: '/backend/state' },
            { text: '批处理调度 (Tasks)', link: '/backend/tasks' },
            { text: '缩略图引擎 (Thumb)', link: '/backend/thumb' },
            { text: 'Tauri 后端 (TUI)', link: '/backend/tauri' },
          ],
        },
      ],
      '/frontend/': [
        {
          text: '前端设计',
          items: [
            { text: '概览', link: '/frontend/' },
            { text: '技术栈', link: '/frontend/stack' },
            { text: '组件树', link: '/frontend/component-tree' },
            { text: '状态管理', link: '/frontend/stores' },
            { text: '控件体系', link: '/frontend/widgets' },
            { text: '布局系统', link: '/frontend/layout' },
            { text: '四级覆盖', link: '/frontend/override' },
            { text: '管线编辑器', link: '/frontend/pipeline-editor' },
            { text: '事件通信', link: '/frontend/events' },
          ],
        },
        {
          text: '2026 新增设计',
          items: [
            { text: '布局总览', link: '/frontend/2026-07-26-photopipeline-layout-design' },
            { text: 'TitleBar', link: '/frontend/2026-07-26-titlebar-design' },
            { text: 'StatusBar', link: '/frontend/2026-07-26-statusbar-design' },
            { text: 'Filmstrip', link: '/frontend/2026-07-26-filmstrip-design' },
            { text: 'PluginBrowser', link: '/frontend/2026-07-26-pluginbrowser-design' },
            { text: 'DAG Editor', link: '/frontend/2026-07-26-dag-editor-design' },
            { text: 'ParameterPanel', link: '/frontend/2026-07-26-parameter-panel-design' },
            { text: 'Batch Components', link: '/frontend/2026-07-26-batch-components-design' },
            { text: 'Preview Canvas', link: '/frontend/2026-07-26-preview-canvas-design' },
            { text: 'Settings Dialog', link: '/frontend/2026-07-26-settings-dialog-design' },
          ],
        },
      ],
      '/plugin/': [
        {
          text: '插件指南',
          items: [
            { text: '插件架构', link: '/plugin/' },
            { text: '算子 SDK', link: '/plugin/ops-sdk' },
            { text: '编写第一个算子', link: '/plugin/tutorial' },
            { text: '参数声明', link: '/plugin/schema-definition' },
            { text: '清单与打包', link: '/plugin/manifest' },
          ],
        },
      ],
      '/dev/': [
        {
          text: '开发指南',
          items: [
            { text: '概览', link: '/dev/' },
            { text: '环境搭建', link: '/dev/setup' },
            { text: '脚本体系', link: '/dev/scripts' },
            { text: '开发工作流', link: '/dev/workflow' },
            { text: 'CI/CD 管道', link: '/dev/ci-cd' },
            { text: '日志系统', link: '/dev/logging' },
            { text: '代码规范', link: '/dev/conventions' },
            { text: '性能基线', link: '/dev/benchmarks' },
            { text: '路径指纹验收', link: '/dev/verification' },
          ],
        },
      ],
      '/testing/': [
        {
          text: '测试设计',
          items: [
            { text: '测试策略', link: '/testing/' },
            { text: '单元测试', link: '/testing/unit-tests' },
            { text: '属性测试', link: '/testing/property-tests' },
            { text: '组件测试', link: '/testing/component-tests' },
            { text: 'E2E 测试框架', link: '/testing/e2e-framework' },
            { text: 'E2E 维护手册', link: '/testing/e2e-guide' },
            { text: 'Watchdog 守护引擎', link: '/testing/watchdog' },
            { text: '降级检测', link: '/testing/degradation' },
          ],
        },
      ],
    },

    socialLinks: [
      { icon: 'github', link: 'https://github.com/gmweinberg/PhotoPipeline' },
    ],

    footer: {
      message: '基于 MIT 协议开源',
      copyright: `Copyright © ${new Date().getFullYear()} Zhang Haozhi`,
    },

    editLink: {
      pattern: 'https://github.com/gmweinberg/PhotoPipeline/edit/main/docs/:path',
      text: '在 GitHub 上编辑此页',
    },
  },

  ignoreDeadLinks: true,

  srcExclude: [
    'superpowers/plans/**',
    'superpowers/specs/2026-07-19-*.md',
    'superpowers/specs/2026-07-2[0-5]-*.md',
    '**/*.checklist.md',
    'plugin-author.md',
    'depth-analysis*.md',
  ],

  vite: {
    // 避免 Vue SFC 编译器处理非文档 markdown 文件
  },

  markdown: {
    lineNumbers: true,
  },

  lastUpdated: true,
})
