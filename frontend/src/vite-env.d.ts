/// <reference types="vite/client" />

declare module '*.css' {
  const content: Record<string, string>;
  export default content;
}

// --- E2E 测试钩子（Playwright spec 依赖） ---
declare global {
  interface Window {
    /** 零延迟日志流：useLogStore 追加式维护，cap 2000 */
    __E2E_LOG_STREAM?: unknown[];
    /** App 挂载后暴露的 store 引用（useLogStore / useToastStore） */
    __stores?: Record<string, unknown>;
  }
}

export {};
