import { defineConfig } from '@playwright/test';

export default defineConfig({
  testDir: './e2e/specs',
  timeout: 60_000,
  expect: { timeout: 10_000 },
  fullyParallel: false,
  retries: 0,
  reporter: [
    ['html', { outputFolder: '../e2e-report' }],
    ['list'],
  ],
  use: {
    baseURL: 'tauri://localhost',
    screenshot: 'on',
    video: 'retain-on-failure',
    trace: 'on-first-retry',
  },
  projects: [
    {
      name: 'imgcore-e2e',
      testDir: './e2e/specs',
      globalSetup: './global-setup',
      globalTeardown: './global-teardown',
    },
  ],
});
