import { execSync, spawn } from 'child_process';
import { existsSync, writeFileSync, mkdirSync } from 'fs';
import { resolve } from 'path';
import { E2E_VERSION } from './version';

const STATE_FILE = resolve(__dirname, '.e2e-state.json');

async function globalSetup() {
  const projectRoot = resolve(__dirname, '../../..');
  const binaryName = 'imgcore-tui';
  const binaryPath = resolve(projectRoot, `target/release/${binaryName}`);

  console.log(`📦 imgcore v${E2E_VERSION.major}.${E2E_VERSION.minor}.${E2E_VERSION.patch}`);
  console.log(`🧪 E2E test v${E2E_VERSION.major}.${E2E_VERSION.minor}.${E2E_VERSION.patch}`);

  // 构建应用
  if (!existsSync(binaryPath)) {
    console.log('🔨 Building imgcore release...');
    execSync('cargo build --release -p imgcore-tui', { cwd: projectRoot, stdio: 'inherit' });
  }

  // 准备测试数据目录
  const testDataDir = resolve(__dirname, 'fixtures');
  console.log(`📁 Test data: ${testDataDir}`);

  // 启动 tauri-driver
  console.log('🚀 Starting tauri-driver...');
  const driver = spawn('tauri-driver', ['--port', '4444'], {
    stdio: 'pipe',
    detached: true,
  });
  driver.stdout.on('data', (d) => process.stdout.write(`[driver] ${d}`));
  driver.stderr.on('data', (d) => process.stderr.write(`[driver] ${d}`));

  // 等待 driver 就绪
  await new Promise<void>((resolve, reject) => {
    const timeout = setTimeout(() => reject(new Error('tauri-driver start timeout')), 15000);
    const check = () => {
      try {
        const sock = require('net').createConnection(4444);
        sock.on('connect', () => { sock.end(); clearTimeout(timeout); resolve(); });
        sock.on('error', () => setTimeout(check, 500));
      } catch { setTimeout(check, 500); }
    };
    check();
  });

  // 启动 imgcore 应用（窗口可见）
  console.log('🖥️  Starting imgcore with visible window...');
  const app = spawn(binaryPath, [], {
    env: {
      ...process.env,
      TAURI_DRIVER_PORT: '4444',
      IMGCORE_LOG: 'debug',
    },
    stdio: 'pipe',
  });
  app.stdout.on('data', (d) => process.stdout.write(`[app] ${d}`));
  app.stderr.on('data', (d) => process.stderr.write(`[app] ${d}`));

  // 保存进程信息
  writeFileSync(STATE_FILE, JSON.stringify({
    appPid: app.pid,
    driverPid: driver.pid,
    testDataDir,
    startTime: new Date().toISOString(),
  }), 'utf-8');

  console.log('✅ Setup complete');
}

export default globalSetup;
