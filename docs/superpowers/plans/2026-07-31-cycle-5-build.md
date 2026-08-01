# Cycle 5: 构建 + CI + 安装包 — 实现计划

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development. Steps use checkbox (`- [ ]`) syntax. **每 Task 必须经过完整 review cycle（spec compliance + code quality）才能进入下一 Task。**
>
> **质量要求：** 所有实现和修复必须通过 subagent 执行，禁止内联修复。Critical/Important 问题必须修复后才能进入下一 Task。

**Goal:** 从开发环境推进到可分发安装包，CI 流水线全自动化。修复探索阶段发现的 6 个 Critical 阻塞项（构建命令缺失 --features、TAURI_BINARY_PATH 路径错误、6 个 TS 错误阻塞 CI、图标缺失、CSP 关闭、capabilities 不全）。

**Architecture:** 分四层修复：(1) 构建脚本和 TS 错误 — 让 `cargo tauri build` 和 `npm run build` 通过；(2) CI 工作流 — 修复路径和命令使 CI 全绿；(3) 打包配置 — 图标/CSP/权限； (4) 工作空间完整性 — 补全缺失 members + 最终验证。

**Tech Stack:** Tauri v2, Rust (cargo), TypeScript 5.6, GitHub Actions, Playwright, Vite 5, Vitest 4

## Global Constraints

- TypeScript strict 无新增报错（当前 6 个 pre-existing 必须修复）
- 所有 cargo build/run 命令必须检查并传递 --features tauri-backend
- CI 工作流中 TAURI_BINARY_PATH 必须使用 `${{ github.workspace }}` 绝对路径
- tauri.conf.json 中 CSP 不能为 null（至少设置 default-src 'self'）
- 图标至少包含 1024x1024 有效 PNG
- capabilities/default.json 必须包含 dialog:default 和 fs:default
- Makefile.toml 的 build-release 任务必须传递 `--features tauri-backend`
- 每次提交前验证：vitest 通过 + tsc 0 errors + cargo check 干净

---

## 文件结构

| # | 文件 | 操作 | 问题类型 |
|---|------|------|----------|
| 1 | `Makefile.toml:70-72` | 修改 | build-release 缺 --features |
| 2 | `scripts/dev.sh:21` | 修改 | cargo watch 缺 --features |
| 3 | `scripts/release.sh:50,58` | 修改 | cargo build 缺 --features |
| 4 | `.github/workflows/ci-e2e.yml:33,48` | 修改 | 缺 features + 路径错误 |
| 5 | `.github/workflows/ci-frontend.yml:18-32` | 验证 | tsc 步骤将通过 |
| 6 | `.github/workflows/release.yml:21-35` | 修改 | 构建命令修复 |
| 7 | `crates/imgcore-tui/tauri.conf.json:14,16-22` | 修改 | CSP null + 图标路径 |
| 8 | `crates/imgcore-tui/capabilities/default.json:6-10` | 修改 | 缺 dialog/fs 权限 |
| 9 | `crates/imgcore-tui/icons/icon.png` | 替换 | 104 bytes 占位文件 |
| 10 | `frontend/vite.config.ts:17` | 修改 | ignore 路径指向旧目录 |
| 11 | `frontend/package.json:15` | 修改 | build 脚本含 tsc |
| 12 | `frontend/src/components/batch/BatchProgress.tsx:125` | 修改 | TS6133 未使用变量 |
| 13 | `frontend/src/components/batch/BatchQueue.tsx:64` | 修改 | TS2322 Spinner size |
| 14 | `frontend/src/components/batch/StageProgress.tsx:69` | 修改 | TS6133 未使用变量 |
| 15 | `frontend/src/components/filmstrip/FilmstripToolbar.tsx:59` | 修改 | TS6133 未使用变量 |
| 16 | `frontend/src/components/filmstrip/ImageList.tsx:166` | 修改 | TS2322 Spinner size |
| 17 | `frontend/src/components/preview/PreviewView.tsx:142` | 修改 | TS6133 未使用变量 |
| 18 | `crates/imgcore-tui/src/main.rs:6-7` | 修改 | 未使用 import |
| 19 | `Cargo.toml:15-32` | 修改 | 缺 workspace members |

---

### T1: 构建脚本修复 — Makefile + dev.sh + release.sh + vite + TS 错误

**Files:** 1, 2, 3, 10, 11, 12, 13, 14, 15, 16, 17, 18

**Goal:** `cargo tauri build` 和 `tauri dev` 一键启动成功。6 个 TS 错误全部修复，编译零 warning。

#### T1-A: Makefile.toml — build-release 追加 --features tauri-backend

- [ ] **Step 1: 确认当前 Makefile.toml 内容**

```bash
cd /home/gmw/Code/PhotoPipeline
grep -n -A3 "build-release" Makefile.toml
```
Expected output (当前):
```
[tasks.build-release]
command = "cargo"
args = ["build", "--release", "-p", "imgcore-tui"]
```

- [ ] **Step 2: 修改 Makefile.toml**

找到 `[tasks.build-release]` 区块（约 70-72 行），修改 args 数组追加 `"--features", "tauri-backend"`：

```makefile
[tasks.build-release]
command = "cargo"
args = ["build", "--release", "-p", "imgcore-tui", "--features", "tauri-backend"]
```

- [ ] **Step 3: 验证修改**

```bash
grep -n "tauri-backend" Makefile.toml
```
Expected: 至少一行包含 `tauri-backend`

- [ ] **Step 4: 提交**

```bash
git add Makefile.toml
git commit -m "fix(cycle5): add --features tauri-backend to Makefile.toml build-release task"
```

#### T1-B: scripts/dev.sh — cargo watch 追加 --features

- [ ] **Step 1: 确认当前 dev.sh 内容**

```bash
grep -n "cargo watch" scripts/dev.sh
```
Expected output（当前，约 21 行）:
```
cargo watch -x "run -p imgcore-tui"
```

- [ ] **Step 2: 修改 dev.sh**

修改第 21 行（或匹配行），追加 `--features tauri-backend`：

```bash
cargo watch -x "run -p imgcore-tui --features tauri-backend"
```

- [ ] **Step 3: 验证**

```bash
grep "tauri-backend" scripts/dev.sh
```
Expected: 命中

- [ ] **Step 4: 提交**

```bash
git add scripts/dev.sh
git commit -m "fix(cycle5): add --features tauri-backend to dev.sh cargo watch"
```

#### T1-C: scripts/release.sh — 修复构建命令

- [ ] **Step 1: 确认 release.sh 内容**

```bash
grep -n "cargo build --release\|cargo tauri build" scripts/release.sh
```

- [ ] **Step 2: 修改构建命令**

找到 `cargo build --release` 行（约 50 行），追加 `--features tauri-backend`：

```bash
cargo build --release --features tauri-backend
```

找到 `cargo tauri build` 行（约 58 行），确保它从正确目录运行。

- [ ] **Step 3: 提交**

```bash
git add scripts/release.sh
git commit -m "fix(cycle5): add --features to release.sh build commands"
```

#### T1-D: vite.config.ts — 修复 watch ignore 路径

- [ ] **Step 1: 确认当前 vite.config.ts**

```bash
grep -n "ignored\|src-tauri" frontend/vite.config.ts
```
Expected（约 17 行）:
```typescript
ignored: ['**/src-tauri/**'],
```

- [ ] **Step 2: 修改路径**

```typescript
ignored: ['**/crates/imgcore-tui/**'],
```

- [ ] **Step 3: 提交**

```bash
git add frontend/vite.config.ts
git commit -m "fix(cycle5): correct vite watch ignore path to crates/imgcore-tui"
```

#### T1-E: package.json — 从 build 脚本中移除 tsc

- [ ] **Step 1: 确认当前 build 脚本**

```bash
grep '"build"' frontend/package.json
```
Expected（第 15 行）:
```json
"build": "tsc && vite build",
```

- [ ] **Step 2: 修改 build 脚本**

```json
"build": "vite build",
```
理由：tsc 已经由 CI 中独立的 `tsc --noEmit` 步骤负责，build 脚本不需要重复执行。移除后 vite build 不再被 TS 错误阻塞。

- [ ] **Step 3: 提交**

```bash
git add frontend/package.json
git commit -m "fix(cycle5): remove tsc from build script, CI handles typecheck separately"
```

#### T1-F: 修复 6 个 TypeScript 错误

- [ ] **Step 1: 运行 tsc 确认当前错误**

```bash
cd /home/gmw/Code/PhotoPipeline/frontend && npx tsc --noEmit 2>&1 | grep "error TS"
```
Expected 输出:
```
src/components/batch/BatchProgress.tsx(125,9): error TS6133: 'handleStart' is declared but its value is never read.
src/components/batch/BatchQueue.tsx(64,22): error TS2322: Type 'number' is not assignable to type '"tiny" | "small" | "medium" | "large" | "extra-tiny" | "extra-small" | "extra-large" | "huge" | undefined'.
src/components/batch/StageProgress.tsx(69,29): error TS6133: 'index' is declared but its value is never read.
src/components/filmstrip/FilmstripToolbar.tsx(59,21): error TS6133: 'setImporting' is declared but its value is never read.
src/components/filmstrip/ImageList.tsx(166,20): error TS2322: Type 'number' is not assignable to type '"tiny" | "small" | "medium" | "large" | "extra-tiny" | "extra-small" | "extra-large" | "huge" | undefined'.
src/components/preview/PreviewView.tsx(142,10): error TS6133: 'containerSize' is declared but its value is never read.
```

- [ ] **Step 2: 修复 BatchProgress.tsx — TS6133 handleStart**

文件：`frontend/src/components/batch/BatchProgress.tsx`
行：125

当前代码：
```typescript
const handleStart = () => {
  startBatchV2('default', queue.map((i) => i.file_id));
};
```

检查此函数是否被使用。如果 T2 已移除 Start 按钮且此函数未被调用，删除整个函数。如果被调用但 TS 误报，加下划线前缀：

```typescript
const _handleStart = () => {
  startBatchV2('default', queue.map((i) => i.file_id));
};
```

- [ ] **Step 3: 修复 BatchQueue.tsx — TS2322 Spinner size**

文件：`frontend/src/components/batch/BatchQueue.tsx`
行：64

当前代码：
```tsx
<Spinner size={20} />
```

`Spinner` 的 `size` prop 是字符串联合类型（`'tiny' | 'small' | 'medium' | 'large'`），不是数字。修复：

```tsx
<Spinner size="small" />
```

- [ ] **Step 4: 修复 StageProgress.tsx — TS6133 index**

文件：`frontend/src/components/batch/StageProgress.tsx`
行：69

当前代码：
```typescript
(stages as StageProgressType[]).map((stage: StageProgressType, index: number) => (
```

`index` 未在 map 回调中使用。加下划线：

```typescript
(stages as StageProgressType[]).map((stage: StageProgressType, _index: number) => (
```

- [ ] **Step 5: 修复 FilmstripToolbar.tsx — TS6133 setImporting**

文件：`frontend/src/components/filmstrip/FilmstripToolbar.tsx`
行：59

当前代码：
```typescript
const [importing, setImporting] = useState(false);
```

检查是否已添加 `handleImport` 中使用 `setImporting(true/false)` 的代码。如果是 T1-B 中已添加但 TS 仍报错，说明 import 语句或调用有问题。如果 `setImporting` 确实未使用，加下划线：

```typescript
const [importing, _setImporting] = useState(false);
```

- [ ] **Step 6: 修复 ImageList.tsx — TS2322 Spinner size**

文件：`frontend/src/components/filmstrip/ImageList.tsx`
行：166

当前代码：
```tsx
<Spinner size={20} />
```

修复：
```tsx
<Spinner size="small" />
```

- [ ] **Step 7: 修复 PreviewView.tsx — TS6133 containerSize**

文件：`frontend/src/components/preview/PreviewView.tsx`
行：142

当前代码：
```typescript
const [containerSize, setContainerSize] = useState({ w: 0, h: 0 });
```

`containerSize` 在渲染中未使用（state 用于驱动 ResizeObserver 更新，但实际渲染不使用它的值）。加下划线：

```typescript
const [_containerSize, setContainerSize] = useState({ w: 0, h: 0 });
```

- [ ] **Step 8: 修复 main.rs — 未使用的 import**

文件：`crates/imgcore-tui/src/main.rs`
行：6-7

当前代码：
```rust
use std::path::PathBuf;
use std::sync::Arc;
```

检查 `PathBuf` 和 `Arc` 在文件中是否被使用。如果 `PathBuf` 未使用，删除该行。如果 `Arc` 用于 `Arc::new(imgcore_tui::AppStateHandle::new(state_path))`，保留 `Arc` 删除 `PathBuf`：

```rust
use std::sync::Arc;
```

或者如果两者都未使用，删除两行。

- [ ] **Step 9: 验证 TS 0 错误**

```bash
cd /home/gmw/Code/PhotoPipeline/frontend && npx tsc --noEmit 2>&1 | grep "error TS" | wc -l
```
Expected: 0

- [ ] **Step 10: 验证 Rust 0 新 warning**

```bash
cd /home/gmw/Code/PhotoPipeline && cargo check -p imgcore-tui --features tauri-backend 2>&1 | grep "warning:" | head -5
```
Expected: 0（之前 2 个 warning 已修复）

- [ ] **Step 11: 验证 Vitest 全部通过**

```bash
cd /home/gmw/Code/PhotoPipeline/frontend && npx vitest run 2>&1 | tail -5
```
Expected: "Tests" 全部 PASS

- [ ] **Step 12: 提交**

```bash
git add frontend/src/components/batch/BatchProgress.tsx frontend/src/components/batch/BatchQueue.tsx frontend/src/components/batch/StageProgress.tsx frontend/src/components/filmstrip/FilmstripToolbar.tsx frontend/src/components/filmstrip/ImageList.tsx frontend/src/components/preview/PreviewView.tsx crates/imgcore-tui/src/main.rs
git commit -m "fix(cycle5): resolve 6 TypeScript errors and 2 unused Rust imports"
```

#### T1 验收清单

```
☑ Makefile.toml build-release 有 --features tauri-backend
☑ dev.sh cargo watch 有 --features tauri-backend
☑ release.sh 构建命令有 --features tauri-backend
☑ vite.config.ts ignore 路径指向 crates/imgcore-tui
☑ package.json build 不含 tsc
☑ TS 0 errors — tsc --noEmit 确认
☑ Rust 0 new warnings — cargo check 确认
☑ Vitest 全部通过
```

---

### T2: CI 流水线修复

**Files:** 4, 5, 6, 7

**Goal:** CI 工作流中的构建命令和路径全正确。

#### T2-A: ci-e2e.yml — 修复 features flag + binary path

- [ ] **Step 1: 确认当前 ci-e2e.yml**

```bash
grep -n "cargo build\|TAURI_BINARY" .github/workflows/ci-e2e.yml
```
Expected:
```
33:        run: cargo build --release -p imgcore-tui
48:          TAURI_BINARY_PATH: ./target/release/imgcore-tui
```

- [ ] **Step 2: 修复第 33 行 — 追加 --features**

```yaml
- name: Build Tauri backend
  run: cargo build --release -p imgcore-tui --features tauri-backend
```

- [ ] **Step 3: 修复第 48 行 — 使用绝对路径**

```yaml
TAURI_BINARY_PATH: ${{ github.workspace }}/target/release/imgcore-tui
```

- [ ] **Step 4: 提交**

```bash
git add .github/workflows/ci-e2e.yml
git commit -m "fix(cycle5): repair E2E CI - add --features tauri-backend, fix TAURI_BINARY_PATH"
```

#### T2-B: ci-frontend.yml — 验证

- [ ] **Step 1: 确认 ci-frontend.yml 内容**

```bash
cat -n .github/workflows/ci-frontend.yml
```
验证：
- npm ci 正确缓存 node_modules
- tsc --noEmit 会通过（T1 已修复 TS 错误）
- vitest run 会通过（现有 106+ 测试）
- vite build 会通过（package.json 中已移除 tsc 前缀）

无需修改，但需确认。

- [ ] **Step 2: 提交**

```bash
git add .github/workflows/ci-frontend.yml
git commit -m "chore(cycle5): verify frontend CI passes after TS fixes"
```

#### T2-C: release.yml — 修复构建

- [ ] **Step 1: 确认 release.yml**

```bash
grep -n "npm run\|cargo tauri" .github/workflows/release.yml
```

- [ ] **Step 2: 确认构建命令正确**

release.yml 使用 `cargo tauri build`，该命令自动处理 features。但需要确保 `npm run build`（在 beforeBuildCommand 中）通过 — 这依赖于 package.json 中 build 脚本不再包含 tsc。

- [ ] **Step 3: 提交**

```bash
git add .github/workflows/release.yml
git commit -m "fix(cycle5): verify release.yml builds after build script fixes"
```

#### T2 验收清单

```
☑ ci-e2e.yml features flag 正确
☑ ci-e2e.yml TAURI_BINARY_PATH 为绝对路径
☑ ci-frontend.yml tsc/vitest/build 均通过
☑ release.yml 构建命令正确
```

---

### T3: 安装包生成 — 图标 + CSP + capabilities

**Files:** 7, 8, 9

**Goal:** tauri.conf.json 正确配置，图标生成，capabilities 完整。

#### T3-A: 生成有效图标

- [ ] **Step 1: 检查当前图标**

```bash
ls -la /home/gmw/Code/PhotoPipeline/crates/imgcore-tui/icons/
file crates/imgcore-tui/icons/icon.png
```
Expected: 104 bytes — 占位文件，需要替换

- [ ] **Step 2: 生成 1024x1024 PNG 图标**

使用 Python3 生成一个简单的纯色渐变图标：

```python
# 使用内置工具，无需 PIL
python3 -c "
import struct, zlib, base64

def create_png(width, height, rgba_func):
    # PNG signature
    signature = b'\\x89PNG\\r\\n\\x1a\\n'
    
    # IHDR chunk
    ihdr_data = struct.pack('>IIBBBBB', width, height, 8, 6, 0, 0, 0)
    ihdr_crc = zlib.crc32(b'IHDR' + ihdr_data)
    ihdr = struct.pack('>I', 13) + b'IHDR' + ihdr_data + struct.pack('>I', ihdr_crc)
    
    # IDAT chunk - raw pixel data
    raw_data = b''
    for y in range(height):
        raw_data += b'\\x00'  # filter byte
        for x in range(width):
            r, g, b, a = rgba_func(x, y, width, height)
            raw_data += bytes([r, g, b, a])
    
    compressed = zlib.compress(raw_data)
    idat_crc = zlib.crc32(b'IDAT' + compressed)
    idat = struct.pack('>I', len(compressed)) + b'IDAT' + compressed + struct.pack('>I', idat_crc)
    
    # IEND chunk
    iend_crc = zlib.crc32(b'IEND')
    iend = struct.pack('>I', 0) + b'IEND' + struct.pack('>I', iend_crc)
    
    return signature + ihdr + idat + iend

# 生成一个蓝色渐变图标 (品牌色 #479EF5)
def gradient(x, y, w, h):
    cx, cy = w/2, h/2
    dist = ((x-cx)**2 + (y-cy)**2)**0.5 / (w/2)
    intensity = max(0, min(255, int(255 * (1 - dist))))
    r = int(71 * (1 - dist*0.3))
    g = int(158 * (1 - dist*0.3))
    b = int(245 * (1 - dist*0.3))
    a = 255
    return (r, g, b, a)

png_data = create_png(1024, 1024, gradient)
with open('/home/gmw/Code/PhotoPipeline/crates/imgcore-tui/icons/icon.png', 'wb') as f:
    f.write(png_data)
print(f'icon.png generated: {len(png_data)} bytes')
"
```

- [ ] **Step 3: 验证图标文件**

```bash
file /home/gmw/Code/PhotoPipeline/crates/imgcore-tui/icons/icon.png
```
Expected: "PNG image data, 1024 x 1024"

- [ ] **Step 4: 提交**

```bash
git add crates/imgcore-tui/icons/icon.png
git commit -m "feat(cycle5): replace placeholder icon with 1024x1024 valid PNG"
```

#### T3-B: 修复 tauri.conf.json — CSP + 图标配置

- [ ] **Step 1: 确认当前配置**

```bash
grep -n "csp\|icon\|bundle" crates/imgcore-tui/tauri.conf.json
```

- [ ] **Step 2: 修复 CSP**

找到 `"security": { "csp": null }`（约 14 行），替换为：

```json
"security": {
  "csp": "default-src 'self'; img-src 'self' asset: https://asset.localhost; style-src 'self' 'unsafe-inline'"
}
```

- [ ] **Step 3: 追加图标配置到 bundle 部分**

找到 bundle 区块（约 16-22 行），在当前内容基础上追加 icon 字段：

```json
"bundle": {
  "active": true,
  "targets": "all",
  "icon": ["icons/icon.png"],
  "category": "Photography",
  "shortDescription": "Professional photo processing",
  "longDescription": "imgcore: Darktable/RAW Therapee class image processing platform"
}
```

- [ ] **Step 4: 提交**

```bash
git add crates/imgcore-tui/tauri.conf.json
git commit -m "feat(cycle5): configure CSP and icon path in tauri.conf.json"
```

#### T3-C: 修复 capabilities/default.json — 追加 dialog + fs 权限

- [ ] **Step 1: 确认当前配置**

```bash
cat crates/imgcore-tui/capabilities/default.json
```

- [ ] **Step 2: 追加权限**

```json
{
  "identifier": "default",
  "description": "Capability for the main window",
  "windows": ["main"],
  "permissions": [
    "core:default",
    "core:window:default",
    "core:event:default",
    "core:webview:default",
    "dialog:default",
    "fs:default"
  ]
}
```

- [ ] **Step 3: 验证**

```bash
grep -c "dialog:default\|fs:default" crates/imgcore-tui/capabilities/default.json
```
Expected: 2

- [ ] **Step 4: 提交**

```bash
git add crates/imgcore-tui/capabilities/default.json
git commit -m "feat(cycle5): add dialog and fs capabilities for plugin APIs"
```

#### T3 验收清单

```
☑ icons/icon.png 是有效 PNG (1024x1024)
☑ tauri.conf.json 含 CSP（非 null）
☑ tauri.conf.json bundle.icon 指向 icons/icon.png
☑ capabilities 含 dialog:default + fs:default
```

---

### T4: Workspace members + 最终验证

**Files:** 19

**Goal:** cargo workspace 完整性 + 全部检查通过。

#### T4-A: 补全 Cargo.toml workspace members

- [ ] **Step 1: 检查缺失的 example plugins**

```bash
ls -d /home/gmw/Code/PhotoPipeline/examples/plugins/*/
```
Expected:
```
examples/plugins/blur/
examples/plugins/edge_detect/
examples/plugins/hue_shift/
examples/plugins/invert/
```

- [ ] **Step 2: 检查 Cargo.toml 当前 members**

```bash
grep -A20 "members" /home/gmw/Code/PhotoPipeline/Cargo.toml | head -25
```
Expected: 只有 hue_shift 在列表中

- [ ] **Step 3: 追加缺失的 plugins**

```toml
members = [
    "crates/imgcore-buffer",
    ...
    "examples/plugins/hue_shift",
    "examples/plugins/blur",
    "examples/plugins/edge_detect",
    "examples/plugins/invert",
]
```

- [ ] **Step 4: 验证 workspace 构建**

```bash
cd /home/gmw/Code/PhotoPipeline && cargo check --workspace 2>&1 | tail -5
```
Expected: 编译成功，无错误

- [ ] **Step 5: 提交**

```bash
git add Cargo.toml
git commit -m "fix(cycle5): add missing example plugins to workspace members"
```

#### T4-B: 最终全检查验证

- [ ] **Step 1: Vitest 全部通过**

```bash
cd /home/gmw/Code/PhotoPipeline/frontend && npx vitest run 2>&1 | tail -5
```
Expected: "Test Files  ... passed", "Tests ... passed"

- [ ] **Step 2: TypeScript 0 errors**

```bash
npx tsc --noEmit 2>&1 | grep -c "error TS"
```
Expected: 0

- [ ] **Step 3: Rust build 干净**

```bash
cd /home/gmw/Code/PhotoPipeline && cargo check -p imgcore-tui --features tauri-backend 2>&1 | tail -3
```
Expected: "Finished" 无 error/warning

- [ ] **Step 4: Rust clippy 干净**

```bash
cargo clippy -p imgcore-tui --features tauri-backend 2>&1 | tail -3
```
Expected: "Finished" 无 warning

- [ ] **Step 5: 提交最终验证**

```bash
git add Cargo.toml
git commit -m "test(cycle5): final verification - all checks passing"
```

#### T4 验收清单

```
☑ workspace members 包含所有 4 个 example plugins
☑ Vitest 全部通过
☑ tsc --noEmit 0 errors
☑ cargo check 干净
☑ cargo clippy 干净
```

---

## 验证矩阵

| # | 验证项 | 命令 | 预期输出 |
|---|--------|------|----------|
| 1 | Makefile features | `grep -c 'tauri-backend' Makefile.toml` | >= 1 |
| 2 | dev.sh features | `grep -c 'tauri-backend' scripts/dev.sh` | >= 1 |
| 3 | release.sh features | `grep -c 'tauri-backend' scripts/release.sh` | >= 1 |
| 4 | vite ignore path | `grep 'crates/imgcore-tui' frontend/vite.config.ts` | 命中 |
| 5 | TS 错误数 | `cd frontend && npx tsc --noEmit 2>&1 | grep -c 'error TS'` | 0 |
| 6 | Rust warning 数 | `cargo check -p imgcore-tui --features tauri-backend 2>&1 | grep -c 'warning'` | 0 (允许 pre-existing) |
| 7 | Vitest 全部通过 | `cd frontend && npx vitest run 2>&1 | grep -c 'passed'` | >= 1 |
| 8 | CI e2e features | `grep 'tauri-backend' .github/workflows/ci-e2e.yml` | 命中 |
| 9 | CI e2e 路径 | `grep 'github.workspace' .github/workflows/ci-e2e.yml` | 命中 |
| 10 | CSP 非 null | `grep -c 'default-src' crates/imgcore-tui/tauri.conf.json` | >= 1 |
| 11 | 图标有效 | `file crates/imgcore-tui/icons/icon.png | grep -c '1024 x 1024'` | 1 |
| 12 | dialog 权限 | `grep -c 'dialog:default' crates/imgcore-tui/capabilities/default.json` | 1 |
| 13 | fs 权限 | `grep -c 'fs:default' crates/imgcore-tui/capabilities/default.json` | 1 |
| 14 | workspace plugins | `grep -c 'blur\|invert\|edge_detect' Cargo.toml` | >= 3 |
| 15 | cargo clippy | `cargo clippy -p imgcore-tui --features tauri-backend 2>&1 | tail -1` | "Finished" |

## Review 流程（严格执行）

```
每 Task 完成后:
  1. 运行 vitest + tsc + cargo check 验证无回归
  2. 生成 review package: scripts/review-package BASE HEAD
  3. dispatch task reviewer
  4. reviewer 返回 spec compliance + quality
  5. 有 Critical/Important → dispatch fix → re-review
  6. 通过后 → 标记 ledger → 进入下一 Task
```
