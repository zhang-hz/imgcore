// frontend/e2e/vitest.config.ts — E2E 独立 vitest 项目（selenium-webdriver + tauri-driver）。
// 与根 vitest.config.ts（src 单测）互不干扰：`npm test` 与 `npm run test:e2e` 各自独立。
// 路径全部基于本文件位置（import.meta.url）解析，不依赖 cwd。
// 关键点：
//  - globalSetup 复用 Task 11 的全局钩子（ESM、default export，审计 F26 后
//    playwright.config.ts 已删除、运行器统一为 vitest）——由它启动
//    tauri-driver(:4444) + zip 解压应用。vitest 已支持 globalSetup 返回
//    teardown 函数，经 global-setup.vitest.ts 包装（复用 global-teardown.ts）。
//  - 单应用实例：fileParallelism=false + 单 worker，spec 串行执行（并行会争用同一 WebDriver）。
//  - testTimeout 60s 与 Task 11 的 fixture 超时约定一致；globalSetup 钩子给足 180s（含 zip 构建）。
import { defineConfig } from 'vitest/config';
import { BaseSequencer, type TestSpecification } from 'vitest/node';
import { fileURLToPath } from 'url';

const here = fileURLToPath(new URL('.', import.meta.url));

/** 固定文件顺序（审计 F25）：按 moduleId 路径排序——单应用实例跨 spec 共享
 *  状态，顺序依赖必须可复现；默认收集顺序实测乱序。 */
class DeterministicSequencer extends BaseSequencer {
  async sort(files: TestSpecification[]): Promise<TestSpecification[]> {
    return [...files].sort((a, b) =>
      String(a.moduleId).localeCompare(String(b.moduleId)));
  }
}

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
    // 审计 F25：固定文件顺序——单应用实例跨 spec 共享状态，顺序依赖必须可复现；
    // 实测默认收集顺序乱序（00-smoke 竟排到最后），按路径排序保证 00 先跑、
    // 12-watchdog-self 与 cycle-* 按预期次序。
    sequence: {
      sequencer: DeterministicSequencer,
    },
  },
});
