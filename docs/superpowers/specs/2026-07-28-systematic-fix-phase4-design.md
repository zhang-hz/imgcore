# 系统性修复 Phase 4 设计规格 — 测试 + CI 加固

> **版本**: 1.0
> **状态**: 设计稿
> **最后更新**: 2026-07-28
> **基于**: `docs/superpowers/reviews/08-tests-ci.md`, `docs/superpowers/reviews/06-error-handling.md`

---

## 1. 范围与目标

### 1.1 范围

修复 CI 管道缺陷、补充关键测试缺口、修复构建脚本问题。

| 子模块 | 修复项数 | 涉及级别 |
|--------|---------|---------|
| 单元测试补充 | 4 项 | 覆盖缺口 |
| CI 工作流修复 | 4 项 | 可靠性 |
| 构建脚本修复 | 2 项 | 正确性 |
| E2E 测试加固 | 2 项 | 可靠性 |
| 现有测试修正 | 2 项 | 正确性 |

### 1.2 目标

- `usePluginStore` + `useToastStore` 获得单元测试覆盖
- API 层错误处理得到测试
- E2E 工作无双重构建
- `tauri-driver` 启动不依赖 sleep
- `check.sh` 正确报告通过/总数
- 现有测试修复已知错误

### 1.3 不在范围内

- 后端/API 层 → Phase 1
- Store 逻辑 → Phase 2
- 组件/CSS → Phase 3
- E2E 测试新增场景 → 后续 Sprint
- 前端覆盖率上报 → 后续 Sprint

---

## 2. 修改清单

| # | 改动 | 文件 | 级别 | 类型 |
|---|------|------|:----:|------|
| P4-1 | 补充 usePluginStore 单元测试 | `frontend/src/__tests__/stores.test.ts` | High | 测试覆盖 |
| P4-2 | 补充 useToastStore 单元测试 | `frontend/src/__tests__/stores.test.ts` | High | 测试覆盖 |
| P4-3 | 补充 API 层错误处理测试 | `frontend/src/__tests__/` | Medium | 测试覆盖 |
| P4-4 | 补充 App.test.tsx 路由渲染测试 | `frontend/src/__tests__/App.test.tsx` | Medium | 测试覆盖 |
| P4-5 | 修复 SliderWidget 测试无 onChange 触发 | `frontend/src/__tests__/widgets.test.tsx` | Medium | 测试正确性 |
| P4-6 | 修复 stores.test.ts toggleMode 从 'edit' 启动 | `frontend/src/__tests__/stores.test.ts` | Low | 测试正确性 |
| P4-7 | E2E 工作流消除双重构建 | `.github/workflows/ci-e2e.yml` | High | CI 可靠性 |
| P4-8 | tauri-driver 启动改为端口轮询 | `.github/workflows/ci-e2e.yml` | High | CI 可靠性 |
| P4-9 | check.sh TOTAL 动态计算 | `scripts/check.sh` | Medium | 脚本正确性 |
| P4-10 | ci-coverage.yml 补充 webkit 依赖 | `.github/workflows/ci-coverage.yml` | Medium | CI 可靠性 |
| P4-11 | E2E 全局依赖（__TEST_ADD_FILES）注入到入口 | `frontend/src/main.tsx` | Medium | 测试基础 |
| P4-12 | Makefile.toml e2e-ui 补充 build-release 依赖 | `Makefile.toml` | Low | 脚本正确性 |

---

## 3. 详细修复设计

### 3.1 P4-1: usePluginStore 单元测试

**测试内容**：

```typescript
describe('usePluginStore', () => {
  beforeEach(() => {
    usePluginStore.setState({
      plugins: [],
      filteredPlugins: [],
      searchQuery: '',
      selectedCategory: null,
      selectedPluginId: null,
      schemas: new Map(),
    });
  });

  it('sets plugins and filteredPlugins on loadPlugins', async () => {
    // 当 operatorsApi.list 返回数据时
    // plugins 和 filteredPlugins 都应更新
  });

  it('filters plugins by search query', () => {
    // setSearch('denoise') → filteredPlugins 只含匹配的
  });

  it('filters plugins by category', () => {
    // 选择 Color 分类 → filteredPlugins 只含 color 类别
  });

  it('clears search when query is empty', () => {
    // setSearch('') → filteredPlugins == plugins
  });

  it('caches schema on loadSchema', () => {
    // 首次调用填充 cache，第二次不调 API
  });

  it('handles loadPlugins API failure gracefully', () => {
    // reject → plugins 保持空数组，不抛异常
  });
});
```

### 3.2 P4-2: useToastStore 单元测试

```typescript
describe('useToastStore', () => {
  beforeEach(() => {
    useToastStore.setState({ toasts: [] });
  });

  it('adds a toast', () => {
    useToastStore.getState().showToast({ type: 'info', title: 'Test' });
    expect(useToastStore.getState().toasts).toHaveLength(1);
  });

  it('dismisses a toast by id', () => {
    const { showToast, dismissToast } = useToastStore.getState();
    showToast({ type: 'info', title: 'Test' });
    const id = useToastStore.getState().toasts[0].id;
    dismissToast(id);
    expect(useToastStore.getState().toasts).toHaveLength(0);
  });

  it('deduplicates by title', () => {
    showToast({ type: 'info', title: 'Same' });
    showToast({ type: 'info', title: 'Same' });
    expect(useToastStore.getState().toasts).toHaveLength(1);
  });

  it('caps max toasts at 5', () => {
    for (let i = 0; i < 6; i++) {
      showToast({ type: 'info', title: `Toast ${i}` });
    }
    expect(useToastStore.getState().toasts.length).toBeLessThanOrEqual(5);
  });

  it('auto-dismisses after duration', async () => {
    jest.useFakeTimers();
    showToast({ type: 'info', title: 'Auto', duration: 100 });
    jest.advanceTimersByTime(100);
    expect(useToastStore.getState().toasts).toHaveLength(0);
    jest.useRealTimers();
  });
});
```

### 3.3 P4-3: API 层错误处理测试

```typescript
describe('ApiClient', () => {
  it('dispatches imgcore:api-error event on failure', async () => {
    const listener = jest.fn();
    window.addEventListener('imgcore:api-error', listener);
    // 模拟 invoke 失败
    // 调用 api.invoke 期望抛异常且 event 被 dispatch
    await expect(api.invoke('test.cmd')).rejects.toThrow();
    expect(listener).toHaveBeenCalled();
    window.removeEventListener('imgcore:api-error', listener);
  });
});
```

### 3.4 P4-4: 路由渲染测试

```typescript
// App.test.tsx 补充
it('renders LibraryView in library mode', () => {
  useAppStore.getState().setMode('library');
  // 检查 GalleryGrid 或 InfoPanel 渲染
});

it('renders BatchView in batch mode', () => {
  useAppStore.getState().setMode('batch');
  // 检查 BatchQueue 或 BatchControls 渲染
});
```

### 3.5 P4-5: SliderWidget 测试

```typescript
// 当前：只渲染不交互
it('renders SliderWidget', () => { render(<SliderWidget />); });

// 补充：模拟滑动
it('calls onChange when slider value changes', () => {
  const onChange = jest.fn();
  const { container } = render(<SliderWidget onChange={onChange} min={0} max={10} value={5} />);
  const input = container.querySelector('input[type="range"]');
  fireEvent.change(input!, { target: { value: '7' } });
  expect(onChange).toHaveBeenCalledWith(7);
});
```

### 3.6 P4-6: stores.test.ts 默认状态对齐

```typescript
// 当前：设置初始状态为 'edit'（非默认）
useAppStore.setState({ mode: 'edit' as AppMode });

// 修复：使用默认值 'develop'
beforeEach(() => {
  useAppStore.setState(useAppStore.getInitialState());
});
```

### 3.7 P4-7: 消除 E2E 双重构建

```yaml
# ci-e2e.yml — 当前
jobs:
  e2e:
    steps:
      - name: Build app            # ← 构建 1
        run: cargo build --release -p imgcore-tui
      - name: Run E2E tests
        run: npm run test:e2e:ci   # ← global-setup 再次构建 2

# 修复：删除 workflow 中的 cargo build，让 global-setup 统一处理
# 或在 workflow 中使用 TAURI_BINARY_PATH 环境变量指向 release binary
```

**推荐方案**：Workflow 构建 binary，通过 env 传递给 Playwright：

```yaml
- name: Build app
  run: cargo build --release -p imgcore-tui
- name: Run E2E tests
  env:
    TAURI_BINARY_PATH: ./target/release/imgcore-tui
  run: npm run test:e2e:ci
```

同时在 `global-setup.ts` 中检查 `process.env.TAURI_BINARY_PATH`，如果存在则跳过构建。

### 3.8 P4-8: tauri-driver 端口轮询

```yaml
# 当前：sleep 3 后启动
- name: Start tauri-driver
  run: |
    tauri-driver --port 4444 &
    sleep 3

# 修复：端口就绪轮询
- name: Start tauri-driver
  run: |
    tauri-driver --port 4444 &
    # 轮询直到端口就绪，最长 15s
    for i in $(seq 1 30); do
      if nc -z localhost 4444 2>/dev/null; then
        echo "tauri-driver ready on port 4444"
        break
      fi
      echo "Waiting for tauri-driver... ($i)"
      sleep 0.5
    done
```

### 3.9 P4-9: check.sh 动态 TOTAL

```bash
# 当前 — 硬编码
TOTAL=9; PASSED=0; FAILED=0

# 修复 — 计数数组
STEPS=()
[[ -z "$SKIP_FMT" ]] && STEPS+=("Rust format")
[[ -z "$SKIP_CLIPPY" ]] && STEPS+=("Rust clippy")
[[ -z "$SKIP_BUILD" ]] && STEPS+=("Rust build")
STEPS+=("Rust test")
[[ -z "$SKIP_NO_TAURI" ]] && STEPS+=("Non-Tauri test")
STEPS+=("TS typecheck")
[[ -z "$SKIP_LINT" ]] && STEPS+=("ESLint")
STEPS+=("Frontend test")
STEPS+=("Frontend build")

TOTAL=${#STEPS[@]}
PASSED=0
FAILED=0

check_step() {
  local num=$1 name="$2" cmd="$3"
  log_step "[$num/$TOTAL] $name"
  if eval "$cmd"; then ((PASSED++)); else ((FAILED++)); fi
}
```

### 3.10 P4-10: ci-coverage 依赖

```yaml
# ci-coverage.yml — 依赖补充
- name: Install system deps
  run: sudo apt-get update && sudo apt-get install -y \
    lcms2-dev libraw-dev libjxl-dev libheif-dev libdav1d-dev \
    libwebkit2gtk-4.1-dev  # ← 新增
```

### 3.11 P4-11: E2E 全局测试依赖

**问题**：`08-errors.spec.ts` 依赖 `window.__TEST_ADD_FILES`，但该全局变量未在生产入口注入。

**修复**：在 `main.tsx` 中添加测试全局的声明（仅在 `import.meta.env.DEV` 时）：

```typescript
// main.tsx — 仅在开发模式下注入测试全局
if (import.meta.env.DEV) {
  (window as any).__TEST_ADD_FILES = async (paths: string[]) => {
    const { useAppStore } = await import('./stores/useAppStore');
    await useAppStore.getState().addFilePaths(paths);
  };
  (window as any).__SIMULATE_SCHEMA_ERROR = async () => {
    // 模拟 schema 加载失败
  };
}
```

### 3.12 P4-12: Makefile.toml e2e-ui 依赖

```toml
# 当前 — 缺 build-release
[tasks.e2e-ui]
description = "Run E2E tests with Playwright UI dashboard"
command = "bash"
args = ["-c", "cd frontend && npm run test:e2e:ui"]

# 修复 — 补充依赖
[tasks.e2e-ui]
description = "Run E2E tests with Playwright UI dashboard"
dependencies = ["build-release"]
command = "bash"
args = ["-c", "cd frontend && npm run test:e2e:ui"]
```

---

## 4. 验收标准

| # | 标准 | 验证方式 |
|---|------|---------|
| 1 | usePluginStore 测试覆盖（≥5 个用例） | `npx vitest run` |
| 2 | useToastStore 测试覆盖（≥5 个用例） | `npx vitest run` |
| 3 | API 层错误事件测试 | `npx vitest run` |
| 4 | App.test.tsx 覆盖所有 3 种模式 | `npx vitest run` |
| 5 | SliderWidget onChange 测试 | `npx vitest run` |
| 6 | CI E2E 无双重 cargo build | 审查 ci-e2e.yml |
| 7 | tauri-driver 使用端口轮询替代 sleep | 审查 ci-e2e.yml |
| 8 | check.sh SKIP_* 时 TOTAL 正确 | 手动运行 `SKIP_FMT=true ./scripts/check.sh` |
| 9 | ci-coverage.yml 安装 webkit 依赖 | 审查 ci-coverage.yml |
| 10 | 测试全局注入在 DEV 模式下 | 审查 main.tsx |
