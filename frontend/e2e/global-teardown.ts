// frontend/e2e/global-teardown.ts — 证据归档 + 进程生命周期清理（ESM；路径经 import.meta.url 推导）
// 审计 F26：旧实现"kill 后即走"——detached 子进程残留（WebKitWebDriver 等）、
// 陈旧 pid 有误杀风险、.e2e-state.json 不清理。重写：
//  - 递归终止子进程（/proc 扫描父 pid）；
//  - 等待进程真正退出（轮询 /proc 存在性，SIGTERM → 5s → SIGKILL）；
//  - 陈旧 pid 防护：进程 cmdline 与 state.binaryPath 不匹配（pid 已被复用）
//    则跳过终止；
//  - 结束后删除 .e2e-state.json（下次运行的 setup 状态不被残留污染）。
import { readFileSync, cpSync, mkdirSync, existsSync, rmSync } from 'fs';
import { spawnSync } from 'child_process';
import { resolve } from 'path';
import { fileURLToPath } from 'url';

const HERE = fileURLToPath(new URL('.', import.meta.url));
const STATE_FILE = resolve(HERE, '.e2e-state.json');

const sleep = (ms: number) => new Promise<void>((r) => setTimeout(r, ms));

/** 读取 /proc/<pid>/cmdline（校验 pid 归属）；不存在/不可读 → null */
function procCmdline(pid: number): string | null {
  try {
    const buf = readFileSync(`/proc/${pid}/cmdline`, 'utf-8');
    return buf.replace(/\0/g, ' ').trim();
  } catch {
    return null;
  }
}

function procAlive(pid: number): boolean {
  return existsSync(`/proc/${pid}`);
}

/** /proc 扫描 pid 的直接子进程 */
function childrenOf(pid: number): number[] {
  try {
    const out = spawnSync('pgrep', ['-P', String(pid)], { encoding: 'utf-8' });
    if (out.status !== 0 || !out.stdout.trim()) return [];
    return out.stdout.trim().split('\n').map((l) => parseInt(l, 10)).filter((n) => !Number.isNaN(n));
  } catch {
    return [];
  }
}

/** 终止进程树（先子后父），等待退出；陈旧 pid（cmdline 不匹配）跳过。 */
async function terminateTree(pid: number, label: string, expectCmdline?: string): Promise<void> {
  if (!Number.isInteger(pid) || pid <= 0 || !procAlive(pid)) return;
  if (expectCmdline) {
    const cmdline = procCmdline(pid);
    // 陈旧 pid 防护：pid 被其他进程复用（cmdline 不匹配）→ 不误杀
    if (cmdline === null || !cmdline.includes(expectCmdline)) {
      console.log(`⚠️  [teardown] ${label} pid=${pid} cmdline 不匹配（${cmdline ?? '已退出'}）——跳过`);
      return;
    }
  }
  // 先递归子进程（detached driver 的残留子进程一并清理）
  for (const child of childrenOf(pid)) {
    await terminateTree(child, `${label}/child`, undefined);
  }
  try { process.kill(pid, 'SIGTERM'); } catch { /* 已退出 */ }
  // 等待退出（5s），未退则 SIGKILL
  for (let i = 0; i < 25 && procAlive(pid); i++) await sleep(200);
  if (procAlive(pid)) {
    try { process.kill(pid, 'SIGKILL'); } catch { /* 已退出 */ }
    await sleep(500);
  }
  console.log(`🛑  [teardown] ${label} pid=${pid} 已终止`);
}

async function globalTeardown() {
  if (!existsSync(STATE_FILE)) {
    console.log('⚠️  No state file found, skipping teardown');
    return;
  }

  const state = JSON.parse(readFileSync(STATE_FILE, 'utf-8'));
  const reportDir = resolve(HERE, `../e2e-report/${state.startTime.replace(/[:.]/g, '-')}`);
  mkdirSync(reportDir, { recursive: true });

  // 终止 Tauri 应用（cmdline 含 binaryPath 校验——陈旧 pid 不误杀）
  console.log('🛑  Stopping imgcore app...');
  await terminateTree(state.appPid, 'imgcore-app', state.binaryPath);

  // 终止 tauri-driver（cmdline 含 tauri-driver 校验）
  await terminateTree(state.driverPid, 'tauri-driver', 'tauri-driver');

  // 收集报告
  const testResultsDir = resolve(HERE, '../test-results');
  if (existsSync(testResultsDir)) {
    cpSync(testResultsDir, `${reportDir}/screenshots/`, { recursive: true });
  }

  // 审计 F26：清理状态文件（避免残留污染下次 setup；setup 本身也幂等清理）
  rmSync(STATE_FILE, { force: true });

  console.log(`📁 Report directory: ${reportDir}`);
}

export default globalTeardown;
