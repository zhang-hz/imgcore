// frontend/e2e/global-setup.ts — 隔离且可复现的 E2E 运行环境（brief Task 11 Step 1）。
// ESM（package.json "type": "module"）：路径一律经 import.meta.url 推导，禁止 __dirname。
// 流程：
//   1. 版本解析（cargo metadata，与 package.sh 同一来源）
//   2. zip 缺失 → 构建（bash scripts/package.sh）
//   3. 隔离准备（spec §12.6）：rm -rf .e2e-run/ + data/output 目录
//   4. 解压 zip → .e2e-run/app/
//   5. fixture 校验（SHA-256 vs manifest；缺失/不符 → 重新生成）
//   6. 启动 tauri-driver（--port 4444，TCP 就绪轮询 15s，保留既有逻辑）
//   7. 启动 WebKitWebDriver（--port 4445 --target=app inspector 端口）——
//      WebKitGTK 自动化链：app 侧 webview 以 WEBKIT_INSPECTOR_SERVER 开启
//      RemoteInspector 自动化端点；driver 侧经 --target 连入已运行的应用。
//      应用侧另需 TAURI_WEBVIEW_AUTOMATION=true（tauri-runtime-wry 判定）。
//   8. 从解压目录启动应用：cwd 隔离 + XDG_DATA_HOME（app data）→ 窗口可见
//   9. 写 .e2e-state.json（appPid/driverPid/zipPath/binaryPath/版本等）
import { execSync, spawn } from 'child_process';
import { existsSync, writeFileSync, mkdirSync, rmSync, readFileSync } from 'fs';
import { createHash } from 'crypto';
import { createConnection } from 'net';
import { resolve } from 'path';
import { fileURLToPath } from 'url';
import { E2E_VERSION } from './version';
import { ROOT, RELEASE_DIR, E2E_RUN_DIR, DATA_DIR, FIXTURES_DIR, OUTPUT_DIR } from './helpers/env';

const HERE = fileURLToPath(new URL('.', import.meta.url));
const STATE_FILE = resolve(HERE, '.e2e-state.json');

/** workspace 根包版本（Cargo.toml 单一来源，与 package.sh 一致） */
function currentVersion(): string {
  const out = execSync('cargo metadata --format-version 1 --no-deps', { cwd: ROOT, encoding: 'utf-8' });
  const meta = JSON.parse(out) as { packages: { name: string; version: string }[] };
  const root = meta.packages.find((p) => p.name === 'imgcore');
  if (!root) throw new Error('cargo metadata: workspace 根包 imgcore 未找到');
  return root.version;
}

function sha256File(p: string): string {
  return createHash('sha256').update(readFileSync(p)).digest('hex');
}

/** 请求一个空闲 TCP 端口（bind :0 后关闭；竞态可接受，仅用于隔离 run） */
async function freePortAsync(): Promise<number> {
  const net = await import('net');
  return new Promise<number>((resolvePort, reject) => {
    const server = net.createServer();
    server.once('error', reject);
    server.listen(0, '127.0.0.1', () => {
      const port = (server.address() as { port: number }).port;
      server.close(() => resolvePort(port));
    });
  });
}


/** 等待 tauri-driver 的 TCP 端口就绪（15s 轮询，既有逻辑保留） */
function waitForDriver(port: number, timeoutMs = 15_000): Promise<void> {
  return new Promise((resolveReady, reject) => {
    const timeout = setTimeout(() => reject(new Error(`tauri-driver start timeout on :${port}`)), timeoutMs);
    const check = () => {
      const sock = createConnection(port, '127.0.0.1');
      sock.on('connect', () => { sock.end(); clearTimeout(timeout); resolveReady(); });
      sock.on('error', () => { sock.destroy(); setTimeout(check, 500); });
    };
    check();
  });
}

async function globalSetup() {
  const version = currentVersion();
  const zipPath = resolve(RELEASE_DIR, `imgcore-${version}-linux-x64.zip`);
  console.log(`📦 imgcore v${version} — E2E 基于完整 zip 包（${E2E_VERSION.compatibleApp}）`);

  // 1. zip 缺失 → 构建
  if (!existsSync(zipPath)) {
    console.log('🔨 Building release + package...');
    execSync('bash scripts/package.sh', { cwd: ROOT, stdio: 'inherit' });
  }

  // 2. 隔离准备（干净运行，spec §12.6）
  rmSync(E2E_RUN_DIR, { recursive: true, force: true });
  mkdirSync(E2E_RUN_DIR, { recursive: true });
  mkdirSync(DATA_DIR, { recursive: true });
  mkdirSync(OUTPUT_DIR, { recursive: true });
  // 应用实测以启动目录为 cwd（tauri 打包行为），imgcore-state.json 与批处理输出
  // 会落在 e2e 上一级（frontend/）——清理残留状态，保证每次运行从空库开始
  rmSync(resolve(HERE, '..', 'imgcore-state.json'), { force: true });

  // 3. 解压 zip
  execSync(`unzip -q -o "${zipPath}" -d "${E2E_RUN_DIR}/app"`, { stdio: 'inherit' });
  const binaryPath = resolve(E2E_RUN_DIR, 'app', `imgcore-${version}-linux-x64`, 'imgcore');
  if (!existsSync(binaryPath)) {
    throw new Error(`zip 解压后二进制缺失: ${binaryPath}`);
  }

  // 4. fixture 校验（SHA-256 vs manifest）
  const manifest = JSON.parse(
    readFileSync(resolve(FIXTURES_DIR, 'manifest.json'), 'utf-8'),
  ) as Record<string, { sha256: string }>;
  for (const [name, meta] of Object.entries(manifest)) {
    const p = resolve(FIXTURES_DIR, name);
    if (!existsSync(p) || sha256File(p) !== meta.sha256) {
      console.log('🔁 Fixture 不匹配，重新生成...');
      execSync('python3 generate-fixtures.py --force', { cwd: resolve(HERE, 'fixtures'), stdio: 'inherit' });
      break;
    }
  }

  // 5. 启动 tauri-driver（既有逻辑保留：spawn --port 4444 + TCP 就绪轮询 15s）
  console.log('🚀 Starting tauri-driver...');
  const driver = spawn('tauri-driver', ['--port', '4444'], { stdio: 'pipe', detached: true });
  driver.stdout.on('data', (d) => process.stdout.write(`[driver] ${d}`));
  driver.stderr.on('data', (d) => process.stderr.write(`[driver] ${d}`));
  await waitForDriver(4444);

  // 6. 启动 WebKitWebDriver（native driver，--target 连入已运行的应用）。
  //    注意：tauri-driver 启动时会自行拉起一个 native driver（默认 4445），
  //    故本 driver 使用独立空闲端口避免冲突。
  //    二进制解析：E2E_NATIVE_DRIVER 显式路径，否则 PATH 上的 WebKitWebDriver。
  const inspectorPort = await freePortAsync();
  const nativeDriverPort = await freePortAsync();
  const nativeDriver = process.env.E2E_NATIVE_DRIVER ?? 'WebKitWebDriver';
  console.log(`🕸️  Starting native driver (${nativeDriver}) :${nativeDriverPort} -> target 127.0.0.1:${inspectorPort}...`);
  const nativeDriverProc = spawn(
    nativeDriver,
    ['-p', String(nativeDriverPort), `--target=127.0.0.1:${inspectorPort}`],
    { stdio: 'pipe', detached: true },
  );
  nativeDriverProc.stdout.on('data', (d) => process.stdout.write(`[native] ${d}`));
  nativeDriverProc.stderr.on('data', (d) => process.stderr.write(`[native] ${d}`));
  await new Promise((r) => setTimeout(r, 1500));

  // 7. 从解压目录启动应用：cwd 隔离（state.json）+ XDG_DATA_HOME（app data）→ 窗口可见。
  //    TAURI_WEBVIEW_AUTOMATION=true 让 tauri-runtime-wry 开启 webview 自动化；
  //    WEBKIT_INSPECTOR_SERVER 指向 WebKitWebDriver 的 --target 端口（WebKitGTK 自动化链）。
  console.log('🖥️  Starting imgcore from zip (isolated run)...');
  const app = spawn(binaryPath, [], {
    cwd: E2E_RUN_DIR,
    env: {
      ...process.env,
      TAURI_DRIVER_PORT: '4444',
      TAURI_WEBVIEW_AUTOMATION: 'true',
      WEBKIT_INSPECTOR_SERVER: `127.0.0.1:${inspectorPort}`,
      IMGCORE_LOG: 'debug',
      XDG_DATA_HOME: DATA_DIR,
    },
    stdio: 'pipe',
  });
  app.stdout.on('data', (d) => process.stdout.write(`[app] ${d}`));
  app.stderr.on('data', (d) => process.stderr.write(`[app] ${d}`));

  // 8. 状态文件（扩展：zipPath/binaryPath/校验和）
  writeFileSync(STATE_FILE, JSON.stringify({
    appPid: app.pid,
    driverPid: driver.pid,
    nativeDriverPid: nativeDriverProc.pid,
    testDataDir: FIXTURES_DIR,
    zipPath,
    binaryPath,
    startTime: new Date().toISOString(),
    appVersion: version,
    compatibleApp: E2E_VERSION.compatibleApp,
  }, null, 2), 'utf-8');
  console.log('✅ Setup complete (isolated run)');
}

export default globalSetup;
