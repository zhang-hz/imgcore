// frontend/e2e/helpers/env.ts
// E2E 路径与共享类型：ROOT 为仓库根（由 e2e/helpers 向上三级）。
// 注：本项目 package.json 为 "type": "module"，Playwright 以 ESM 加载测试文件，
// __dirname 不可用（brief 原样为 __dirname 会抛 ReferenceError），
// 故以 import.meta.url 推导 —— 导出的常量值与 brief 完全一致。
import { resolve } from 'path';
import { homedir } from 'os';
import { fileURLToPath } from 'url';

const HERE = fileURLToPath(new URL('.', import.meta.url));

/** tauri app_data_dir 的 Linux 定位（~/.local/share/<identifier>，实测忽略
 *  XDG_DATA_HOME——与 thumb_cache/render_cache 落点一致） */
function osHomedir(): string {
  return homedir();
}

export const ROOT = resolve(HERE, '../../..');
export const RELEASE_DIR = resolve(ROOT, 'release');
export const E2E_RUN_DIR = resolve(HERE, '..', '.e2e-run');
export const OUTPUT_DIR = resolve(E2E_RUN_DIR, 'output');
export const DATA_DIR = resolve(E2E_RUN_DIR, 'data');
/** fixtures 源目录（manifest 校验/重新生成） */
export const FIXTURES_SRC_DIR = resolve(HERE, '..', 'fixtures', 'real');
/**
 * fixtures 运行目录 = 应用数据目录（tauri app_data_dir）内的副本。
 * 审计 F25：tauri 的 app_data_dir 在 Linux 上为 ~/.local/share/dev.imgcore.app
 * （实测忽略 XDG_DATA_HOME——XDG 只影响 WebKit 存储；thumb_cache/render_cache
 * 均落于该目录），asset protocol scope（$APPDATA/**）覆盖它。源目录
 * （frontend/e2e/fixtures）不在 scope 内——原图经 convertFileSrc 加载会触发
 * "asset protocol not configured" 错误级日志；且源目录位于应用默认输出目录
 * （cwd=frontend/）之内，触发批处理 F23 的 batch_output_conflict。副本同时
 * 解决两者：原始文件路径可经 asset 加载，且不再位于输出目录内。
 * 副本由 global-setup 在 fixture 校验后创建（每次运行先清理旧副本）。
 */
export const FIXTURES_DIR = resolve(osHomedir(), '.local', 'share', 'dev.imgcore.app', 'fixtures-real');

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
