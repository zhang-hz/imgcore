// frontend/e2e/global-teardown.ts — 证据归档（ESM；路径经 import.meta.url 推导）
import { readFileSync, cpSync, mkdirSync, existsSync } from 'fs';
import { resolve } from 'path';
import { fileURLToPath } from 'url';

const HERE = fileURLToPath(new URL('.', import.meta.url));
const STATE_FILE = resolve(HERE, '.e2e-state.json');

async function globalTeardown() {
  if (!existsSync(STATE_FILE)) {
    console.log('⚠️  No state file found, skipping teardown');
    return;
  }

  const state = JSON.parse(readFileSync(STATE_FILE, 'utf-8'));
  const reportDir = resolve(HERE, `../e2e-report/${state.startTime.replace(/[:.]/g, '-')}`);
  mkdirSync(reportDir, { recursive: true });

  // 终止 Tauri 应用
  console.log('🛑  Stopping imgcore app...');
  try { process.kill(state.appPid, 'SIGTERM'); } catch { /* ok */ }

  // 终止 tauri-driver
  try { process.kill(state.driverPid, 'SIGTERM'); } catch { /* ok */ }

  // 终止 native WebKitWebDriver（如存在）
  if (state.nativeDriverPid) {
    try { process.kill(state.nativeDriverPid, 'SIGTERM'); } catch { /* ok */ }
  }

  // 收集报告
  const testResultsDir = resolve(HERE, '../test-results');
  if (existsSync(testResultsDir)) {
    cpSync(testResultsDir, `${reportDir}/screenshots/`, { recursive: true });
  }

  console.log(`📁 Report directory: ${reportDir}`);
}

export default globalTeardown;
