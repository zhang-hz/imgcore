// frontend/e2e/actions/asserts.ts — 日志流 / 文件系统断言原语（WebDriver 适配：字符串 evaluate）
import { existsSync, readFileSync } from 'fs';
import type { E2EPage as Page } from '../webdriver/adapter';
import type { E2ELogEntry } from '../helpers/env';

/** 读取页面内 __E2E_LOG_STREAM（T3b 零延迟通道；字符串 evaluate 形态） */
async function readLogStream(page: Page): Promise<E2ELogEntry[]> {
  return page.evaluate(() => (window as unknown as { __E2E_LOG_STREAM?: E2ELogEntry[] }).__E2E_LOG_STREAM ?? []);
}

/**
 * 按序匹配日志链：steps 中每项在流中按顺序出现（允许中间有其他条目）。
 * 任一缺失 → 抛错（含缺失清单与当前流尾部）。
 * `from`（可选）：从流下标处开始匹配——供 10/11 指纹套件做增量窗口断言
 * （跨测试/跨 spec 的既有条目不得满足本窗口的链）。
 */
export async function expectLogChain(
  page: Page,
  steps: { code: string; level?: string }[],
  from = 0,
): Promise<void> {
  const stream = await readLogStream(page);
  let cursor = Math.min(from, stream.length);
  const missing: string[] = [];
  for (const want of steps) {
    let found = -1;
    for (let i = cursor; i < stream.length; i++) {
      const e = stream[i];
      if (e.code === want.code && (!want.level || e.level === want.level)) { found = i; break; }
    }
    if (found === -1) missing.push(`${want.code}${want.level ? `@${want.level}` : ''}`);
    else cursor = found + 1;
  }
  if (missing.length > 0) {
    throw new Error(`日志链缺失 ${missing.join(', ')}；当前流尾部: ${JSON.stringify(stream.slice(-5))}`);
  }
}

/** 断言流中不存在指定 code 的日志；命中 → 抛错。
 * `from`（可选）：只看 [from, …) 窗口——审计 F25：全流断言可被前序 spec 的
 * 历史条目满足（如 12-watchdog-self 注入的 degraded），调用方应传测试起点。 */
export async function expectNoLogEntry(page: Page, code: string, from = 0): Promise<void> {
  const stream = await readLogStream(page);
  const hit = stream.slice(from).filter((e) => e.code === code);
  if (hit.length > 0) throw new Error(`发现非预期日志 ${code}: ${JSON.stringify(hit)}`);
}

/** Node fs 断言：文件必须存在（test 进程侧） */
export function expectFileExists(absPath: string): void {
  if (!existsSync(absPath)) throw new Error(`期望文件存在但未找到: ${absPath}`);
}

/** Node fs 断言：两文件字节级不等（输出 ≠ 原图） */
export function expectFileDiffers(a: string, b: string): void {
  expectFileExists(a);
  expectFileExists(b);
  const [ba, bb] = [readFileSync(a), readFileSync(b)];
  if (ba.equals(bb)) throw new Error(`期望文件内容不同但完全一致: ${a} vs ${b}`);
}
