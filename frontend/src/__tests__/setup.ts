/// <reference types="vitest" />
import '@testing-library/jest-dom';

// Mock Tauri event module since it's not available in test environment
vi.mock('@tauri-apps/api/event', () => ({
  listen: vi.fn(() => Promise.resolve(() => {})),
}));

// Mock Tauri core invoke
vi.mock('@tauri-apps/api/core', () => ({
  invoke: vi.fn(),
  // F07/F31：convertFileSrc 在非 Tauri 环境（jsdom）返回原路径——
  // 组件经它构造 asset 协议 URL，测试断言 src 含绝对路径
  convertFileSrc: (path: string) => path,
}));

// Mock ResizeObserver for ReactFlow
(globalThis as any).ResizeObserver = class ResizeObserver {
  observe() {}
  unobserve() {}
  disconnect() {}
};
