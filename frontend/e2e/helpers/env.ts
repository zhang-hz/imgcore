// frontend/e2e/helpers/env.ts
// E2E 路径与共享类型：ROOT 为仓库根（由 e2e/helpers 向上三级）。
// 注：本项目 package.json 为 "type": "module"，Playwright 以 ESM 加载测试文件，
// __dirname 不可用（brief 原样为 __dirname 会抛 ReferenceError），
// 故以 import.meta.url 推导 —— 导出的常量值与 brief 完全一致。
import { resolve } from 'path';
import { fileURLToPath } from 'url';

const HERE = fileURLToPath(new URL('.', import.meta.url));

export const ROOT = resolve(HERE, '../../..');
export const RELEASE_DIR = resolve(ROOT, 'release');
export const E2E_RUN_DIR = resolve(HERE, '..', '.e2e-run');
export const FIXTURES_DIR = resolve(HERE, '..', 'fixtures', 'real');
export const OUTPUT_DIR = resolve(E2E_RUN_DIR, 'output');
export const DATA_DIR = resolve(E2E_RUN_DIR, 'data');

/** 打包文件名 fallback（T7b 约定）：实际版本由 global-setup 通过 cargo metadata 动态解析 */
export const ZIP_NAME = 'imgcore-0.1.0-linux-x64.zip';

/**
 * T3b `window.__E2E_LOG_STREAM` 中单条日志/事件的结构。
 * 前端 useLogStore 维护：append-only 数组（cap 2000），字段 code/level/message/source/timestamp，
 * 后端事件（batch_progress 等）经 kind/state/done 等扩展字段进入同一流。
 */
export interface E2ELogEntry {
  code: string;
  level: string;
  message?: string;
  source?: string;
  timestamp?: number;
  kind?: string;
  state?: string;
  done?: number;
  [key: string]: unknown;
}
