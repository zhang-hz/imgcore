// frontend/e2e/global-setup.vitest.ts — vitest 4 钩子包装器。
// vitest 4 移除了 globalTeardown 配置项（改为 globalSetup 返回 teardown 函数），
// 故此处复用 Task 11 的 playwright 全局钩子（原样 import，零改动）：
//   - global-setup.ts    启动 tauri-driver(:4444) + 从 zip 解压启动应用（写入 .e2e-state.json）
//   - global-teardown.ts 终止进程 + 证据归档（e2e-report/<startTime>/）
import setup from './global-setup';
import teardown from './global-teardown';

export default async function vitestGlobalSetup() {
  await setup();
  return async () => {
    await teardown();
  };
}
