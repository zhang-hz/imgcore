// frontend/e2e/vitest.config.ts — E2E 独立 vitest 项目（selenium-webdriver + tauri-driver）。
// 与根 vitest.config.ts（src 单测）互不干扰：`npm test` 与 `npm run test:e2e` 各自独立。
// 路径全部基于本文件位置（import.meta.url）解析，不依赖 cwd。
// 关键点：
//  - globalSetup 复用 Task 11 的 playwright 全局钩子（ESM、default export）——由它启动
//    tauri-driver(:4444) + zip 解压应用。vitest 4 已移除 globalTeardown 配置项，
//    故经 global-setup.vitest.ts 包装：setup 后返回 teardown 函数（复用 global-teardown.ts）。
//  - 单应用实例：fileParallelism=false + 单 worker，spec 串行执行（并行会争用同一 WebDriver）。
//  - testTimeout 60s 与 Task 11 的 fixture 超时约定一致；globalSetup 钩子给足 180s（含 zip 构建）。
import { defineConfig } from 'vitest/config';
import { fileURLToPath } from 'url';

const here = fileURLToPath(new URL('.', import.meta.url));

export default defineConfig({
  test: {
    root: here,
    include: ['specs/**/*.spec.ts'],
    globalSetup: ['./global-setup.vitest.ts'],
    testTimeout: 60_000,
    hookTimeout: 180_000,
    environment: 'node',
    fileParallelism: false,
    pool: 'forks',
    maxWorkers: 1,
  },
});
