import { defineConfig } from '@playwright/test';

// 本配置位于 frontend/e2e/ 下 —— 相对路径均相对本文件（npm run test:e2e 经
// --config e2e/playwright.config.ts 显式指定）。
export default defineConfig({
  testDir: './specs',
  timeout: 60_000,
  expect: { timeout: 10_000 },
  fullyParallel: false,
  workers: 1, // 单 tauri-driver / 单应用实例：并行 worker 会争用同一 WebDriver 会话
  retries: 0,
  reporter: [
    ['html', { outputFolder: '../e2e-report' }],
    ['json', { outputFile: '../e2e-report/results.json' }],
    ['list'],
  ],
  // globalSetup/globalTeardown 是顶层配置项（不属于 project）
  globalSetup: './global-setup',
  globalTeardown: './global-teardown',
  use: {
    baseURL: 'tauri://localhost',
    screenshot: 'on',
    video: 'retain-on-failure',
    trace: 'on-first-retry',
  },
  projects: [
    {
      name: 'imgcore-e2e',
      testDir: './specs',
    },
  ],
});
