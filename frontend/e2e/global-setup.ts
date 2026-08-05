// frontend/e2e/global-setup.ts — 隔离且可复现的 E2E 运行环境（brief Task 11 Step 1）。
// ESM（package.json "type": "module"）：路径一律经 import.meta.url 推导，禁止 __dirname。
// 流程：
//   1. 版本解析（cargo metadata，与 package.sh 同一来源）
//   2. zip 缺失 → 构建（bash scripts/package.sh）
//   3. 隔离准备（spec §12.6）：rm -rf .e2e-run/ + data/output 目录
//   4. 解压 zip → .e2e-run/app/
//   5. fixture 校验（SHA-256 vs manifest；缺失/不符 → 重新生成）
//   6. 启动 tauri-driver（--port 4444，TCP 就绪轮询 15s + 进程 error/exit 监听）
//   7. 从解压目录启动应用：cwd 隔离 + XDG_DATA_HOME（app data）→ 窗口可见
//      （TAURI_WEBVIEW_AUTOMATION=true；审计 F26：移除死接线的 WebKitWebDriver
//      进程——adapter 只连 :4444，4445 无人使用；tauri-driver 自行管理自动化链）
//   8. 写 .e2e-state.json（appPid/driverPid/appStart/zipPath/binaryPath/版本等）
import { execSync, spawn } from 'child_process';
import { existsSync, writeFileSync, mkdirSync, rmSync, readFileSync } from 'fs';
import { createHash } from 'crypto';
import { createConnection } from 'net';
import { resolve } from 'path';
import { fileURLToPath } from 'url';
import { E2E_VERSION } from './version';
import { ROOT, RELEASE_DIR, E2E_RUN_DIR, DATA_DIR, FIXTURES_SRC_DIR, FIXTURES_DIR, OUTPUT_DIR } from './helpers/env';

const HERE = fileURLToPath(new URL('.', import.meta.url));
const STATE_FILE = resolve(HERE, '.e2e-state.json');

/** setup 是否已完成（teardown 阶段的应用退出属预期终止，不抛错） */
let setupComplete = false;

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

  // 4. fixture 校验（SHA-256 vs manifest，对源目录进行）
  const manifest = JSON.parse(
    readFileSync(resolve(FIXTURES_SRC_DIR, 'manifest.json'), 'utf-8'),
  ) as Record<string, { sha256: string }>;
  for (const [name, meta] of Object.entries(manifest)) {
    const p = resolve(FIXTURES_SRC_DIR, name);
    if (!existsSync(p) || sha256File(p) !== meta.sha256) {
      console.log('🔁 Fixture 不匹配，重新生成...');
      execSync('python3 generate-fixtures.py --force', { cwd: resolve(HERE, 'fixtures'), stdio: 'inherit' });
      break;
    }
  }
  // 4b. 审计 F25：把 fixtures 复制进应用数据目录（tauri app_data_dir =
  //     ~/.local/share/dev.imgcore.app，asset protocol scope $APPDATA/** 覆盖）——
  //     源目录路径经 convertFileSrc 加载触发 asset 错误日志，且位于应用默认
  //     输出目录（cwd=frontend/）之内触发 batch_output_conflict。
  mkdirSync(resolve(FIXTURES_DIR, '..'), { recursive: true });
  rmSync(FIXTURES_DIR, { recursive: true, force: true });
  execSync(`cp -r "${FIXTURES_SRC_DIR}" "${FIXTURES_DIR}"`, { stdio: 'inherit' });

  // 5. 启动 tauri-driver（spawn --port 4444 + TCP 就绪轮询 15s）。
  //    审计 F26：挂 on('error')/on('exit')——进程启动失败/中途退出给出可读错误，
  //    不再静默失败。
  console.log('🚀 Starting tauri-driver...');
  const driver = spawn('tauri-driver', ['--port', '4444'], { stdio: 'pipe', detached: true });
  driver.stdout.on('data', (d) => process.stdout.write(`[driver] ${d}`));
  driver.stderr.on('data', (d) => process.stderr.write(`[driver] ${d}`));
  driver.on('error', (err) => {
    throw new Error(`tauri-driver 启动失败: ${err.message}`);
  });
  driver.on('exit', (code, signal) => {
    console.error(`⚠️  tauri-driver 提前退出（code=${code}, signal=${signal}）——测试将无法建立 WebDriver 会话`);
  });
  await waitForDriver(4444);

  // 6. 审计 F26：移除死接线的 WebKitWebDriver 进程——adapter 只连接 :4444
  //    （createTauriSession → usingServer localhost:4444），4445 端口无人使用；
  //    tauri-driver 自行管理其 webkit 自动化链。无固定睡眠。

  // 7. 从解压目录启动应用：cwd 隔离（state.json）+ XDG_DATA_HOME（app data）→ 窗口可见。
  //    TAURI_WEBVIEW_AUTOMATION=true 让 tauri-runtime-wry 开启 webview 自动化。
  console.log('🖥️  Starting imgcore from zip (isolated run)...');
  const app = spawn(binaryPath, [], {
    cwd: E2E_RUN_DIR,
    env: {
      ...process.env,
      TAURI_DRIVER_PORT: '4444',
      TAURI_WEBVIEW_AUTOMATION: 'true',
      IMGCORE_LOG: 'debug',
      XDG_DATA_HOME: DATA_DIR,
    },
    stdio: 'pipe',
  });
  app.stdout.on('data', (d) => process.stdout.write(`[app] ${d}`));
  app.stderr.on('data', (d) => process.stderr.write(`[app] ${d}`));
  // 审计 F26：进程错误/退出监听——应用启动失败立即报错，而非等到会话超时。
  // setup 完成后的退出（global-teardown 的预期终止）只记录不抛错。
  app.on('error', (err) => {
    throw new Error(`应用启动失败（${binaryPath}）: ${err.message}`);
  });
  app.on('exit', (code, signal) => {
    if (setupComplete) {
      console.error(`ℹ️  [setup] 应用在 teardown 阶段退出（code=${code}, signal=${signal}）`);
      return;
    }
    throw new Error(`应用提前退出（code=${code}, signal=${signal}）——请检查 zip 二进制与运行环境（DISPLAY/tauri-driver）`);
  });

  // 8. 状态文件（扩展：zipPath/binaryPath/校验和；审计 F26：appStart 用于
  //    teardown 的陈旧 pid 校验）
  writeFileSync(STATE_FILE, JSON.stringify({
    appPid: app.pid,
    driverPid: driver.pid,
    appStart: Date.now(),
    testDataDir: FIXTURES_DIR,
    zipPath,
    binaryPath,
    startTime: new Date().toISOString(),
    appVersion: version,
    compatibleApp: E2E_VERSION.compatibleApp,
  }, null, 2), 'utf-8');
  setupComplete = true;
  console.log('✅ Setup complete (isolated run)');
}

export default globalSetup;
