# 系统性修复 Phase 4 实现计划 — 测试 + CI 加固

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Add tests for 2 uncovered stores, fix CI build issues, improve test quality.

**Architecture:** 4 tasks: (T1) store tests for Plugin+Toast, (T2) test correctness fixes + API test, (T3) CI/workflow fixes, (T4) scripts + E2E improvements.

**Tech Stack:** Vitest, Playwright, GitHub Actions, TypeScript

---

### Task 1: Store 测试 — usePluginStore + useToastStore

**Files:**
- Modify: `frontend/src/__tests__/stores.test.ts`

Add describe blocks for the 2 uncovered stores with test cases from the spec.

**usePluginStore tests (6 cases):**
- sets plugins and filteredPlugins on loadPlugins
- filters plugins by search query
- filters plugins by category (must include selectedCategory!)
- clears search when query is empty
- caches schema on loadSchema
- handles loadPlugins API failure gracefully

**useToastStore tests (5 cases):**
- adds a toast
- dismisses a toast by id
- deduplicates by title
- caps max toasts at 5
- auto-dismisses after duration (jest.useFakeTimers)

- [ ] **Commit:** `test(stores): add usePluginStore and useToastStore tests`

---

### Task 2: 测试正确性修复 + API 测试

**Files:**
- Modify: `frontend/src/__tests__/widgets.test.tsx` (P4-5)
- Modify: `frontend/src/__tests__/stores.test.ts` (P4-6)
- Modify: `frontend/src/__tests__/App.test.tsx` (P4-4)
- Create/Modify: `frontend/src/__tests__/api.test.ts` (P4-3)

**P4-5 SliderWidget:** Add onChange interaction test:
```typescript
it('calls onChange when slider value changes', () => {
  const onChange = jest.fn();
  const { container } = render(<SliderWidget onChange={onChange} min={0} max={10} value={5} />);
  const input = container.querySelector('input[type="range"]');
  fireEvent.change(input!, { target: { value: '7' } });
  expect(onChange).toHaveBeenCalledWith(7);
});
```

**P4-6 stores.test.ts:** Fix initial state from `'edit'` to `'develop'` in `beforeEach`.

**P4-4 App.test.tsx:** Add library and batch mode rendering tests.

**P4-3 API error test:** Add test that `imgcore:api-error` CustomEvent is dispatched on invoke failure.

- [ ] **Commit:** `test(correctness): fix test init state, add Slider interaction, API error test, mode routing`

---

### Task 3: CI 工作流修复

**Files:**
- Modify: `.github/workflows/ci-e2e.yml` (P4-7, P4-8)
- Modify: `.github/workflows/ci-coverage.yml` (P4-10)

**P4-7 ci-e2e.yml:** Add `TAURI_BINARY_PATH` env to E2E step so global-setup doesn't rebuild.

**P4-8 ci-e2e.yml:** Replace `sleep 3` with port polling loop:
```yaml
- name: Start tauri-driver
  run: |
    tauri-driver --port 4444 &
    for i in $(seq 1 30); do
      if nc -z localhost 4444 2>/dev/null; then
        echo "tauri-driver ready"
        break
      fi
      sleep 0.5
    done
```

**P4-10 ci-coverage.yml:** Add `libwebkit2gtk-4.1-dev` to system deps.

- [ ] **Commit:** `fix(ci): eliminate double build, port-poll tauri-driver, add webkit dep`

---

### Task 4: 脚本 + E2E 配置修复

**Files:**
- Modify: `scripts/check.sh` (P4-9)
- Modify: `frontend/src/main.tsx` (P4-11)
- Modify: `Makefile.toml` (P4-12)

**P4-9 check.sh:** Replace hardcoded `TOTAL=9` with dynamic array from STEPS.

**P4-11 main.tsx:** Add DEV-only global test hooks:
```typescript
if (import.meta.env.DEV) {
  (window as any).__TEST_ADD_FILES = async (paths: string[]) => {
    const { useAppStore } = await import('./stores/useAppStore');
    await useAppStore.getState().addFilePaths?.(paths);
  };
}
```

**P4-12 Makefile.toml:** Add `dependencies = ["build-release"]` to e2e-ui task.

- [ ] **Commit:** `fix(scripts): dynamic check.sh count, test globals in dev mode, e2e-ui dep`
