// frontend/e2e/global-setup.vitest.ts — vitest 全局钩子包装器。
// vitest 支持 globalSetup 返回 teardown 函数（复用 Task 11 的全局钩子，原样 import）：
//   - global-setup.ts    启动 tauri-driver(:4444) + 从 zip 解压启动应用（写入 .e2e-state.json）
//   - global-teardown.ts 终止进程树 + 证据归档（e2e-report/<startTime>/）+ 清理状态文件
// 审计 F26 后运行器统一为 vitest（playwright.config.ts 已删除）。
import setup from './global-setup';
import teardown from './global-teardown';

export default async function vitestGlobalSetup() {
  await setup();
  return async () => {
    await teardown();
  };
}
