import { readFileSync, cpSync, mkdirSync, existsSync } from 'fs';
import { resolve } from 'path';

const STATE_FILE = resolve(__dirname, '.e2e-state.json');

async function globalTeardown() {
  if (!existsSync(STATE_FILE)) {
    console.log('⚠️  No state file found, skipping teardown');
    return;
  }

  const state = JSON.parse(readFileSync(STATE_FILE, 'utf-8'));
  const reportDir = resolve(__dirname, `../e2e-report/${state.startTime.replace(/[:.]/g, '-')}`);
  mkdirSync(reportDir, { recursive: true });

  // 终止 Tauri 应用
  console.log('🛑  Stopping imgcore app...');
  try { process.kill(state.appPid, 'SIGTERM'); } catch { /* ok */ }

  // 终止 tauri-driver
  try { process.kill(state.driverPid, 'SIGTERM'); } catch { /* ok */ }

  // 收集报告
  const testResultsDir = resolve(__dirname, '../test-results');
  if (existsSync(testResultsDir)) {
    cpSync(testResultsDir, `${reportDir}/screenshots/`, { recursive: true });
  }

  console.log(`📁 Report directory: ${reportDir}`);
}

export default globalTeardown;
