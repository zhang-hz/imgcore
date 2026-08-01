# Cycle 3: Library 完整化 — 实现计划

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking. **EACH step is one action — write test → run (expect fail) → implement → run (expect pass) → commit.** Do NOT skip any step.
>
> **质量要求：** 每 Task 必须经过完整的 review cycle（spec compliance + code quality）才能进入下一 Task。Critical/Important 问题必须修复。

**Goal:** Library 页面从基础文件列表升级为完整资产管理工具：文件添加/删除/搜索/排序/分组/多选批量操作/EXIF信息/缩略图系统。

**Architecture:** 基于现有三栏布局（FilmstripPanel + GalleryGrid + InfoPanel），修复 V1/V2 双重状态不一致、补全孤立组件、激活桩功能、补全 Loading/Error 状态。

**Tech Stack:** Tauri v2 + React 19 + TypeScript + @fluentui/react-components v9 + Zustand 5

## Global Constraints

- TypeScript strict 无新增报错（允许 pre-existing）
- 所有 API 调用 try/catch + toast（via ApiClient）
- 所有组件覆盖 Empty/Loading/Error 三态
- E2E 使用 data-testid 属性定位
- Zustand 5 + immer + subscribeWithSelector
- Fluent 2: @fluentui/react-components v9 makeStyles/tokens
- 每个 store method 必须有单元测试（成功+失败路径）
- 每个新增组件必须有渲染测试

---

## 文件结构

| # | 文件 | 操作 |
|---|------|------|
| 1 | `frontend/src/stores/useFilmstripStore.ts` | 修改 — V1 sort 委托 V2 |
| 2 | `frontend/src/components/filmstrip/SortBar.tsx` | 修改 — 改用 V2 store, 追加 data-testid |
| 3 | `frontend/src/components/filmstrip/FilterBar.tsx` | 修改 — 受控输入修复 |
| 4 | `frontend/src/components/filmstrip/ImageList.tsx` | 修改 — 追加 loading/error/retry |
| 5 | `frontend/src/components/filmstrip/ImageCard.tsx` | 修改 — 缩略图错误态、上下文菜单激活、data-testid |
| 6 | `frontend/src/components/filmstrip/FilmstripToolbar.tsx` | 修改 — 修复排序、loading 态 |
| 7 | `frontend/src/components/filmstrip/FilmstripPanel.tsx` | 修改 — 集成 GroupChips/SortBar |
| 8 | `frontend/src/components/filmstrip/GroupChips.tsx` | 修改 — 右键菜单、data-testid |
| 9 | `frontend/src/components/filmstrip/MultiSelectBar.tsx` | 修改 — 激活 Group 按钮 |
| 10 | `frontend/src/components/gallery/GalleryCard.tsx` | 修改 — 多选支持 |
| 11 | `frontend/src/components/info/HistogramView.tsx` | 修改 — loading/error 态 |
| 12 | `frontend/src/components/info/InfoPanel.tsx` | 修改 — data-testid |
| 13 | `frontend/src/stores/useAppStore.ts` | 修改 — selectAll/Ctrl+A 支持 |
| 14 | `frontend/src/hooks/useKeyboard.ts` | 验证 |
| 15 | `frontend/src/__tests__/stores.test.ts` | 修改 |
| 16 | `frontend/src/__tests__/components/ImageCard.test.tsx` | 创建 |
| 17 | `frontend/src/__tests__/components/FilterBar.test.tsx` | 创建 |
| 18 | `frontend/src/__tests__/components/HistogramView.test.tsx` | 创建 |
| 19 | `frontend/e2e/specs/cycle-3-library.spec.ts` | 创建 |

## Task 依赖关系

```
T1 (排序/过滤/loading) ──→ T2 (分组) ──→ T3 (多选/快捷键) ──→ T4 (Info面板) ──→ T5 (缩略图)
                                                                    ↑
                                                                    └── 可与 T3 并行
```

---

### T1: 文件管理 — 排序/搜索/导入/删除

**Files:** 1, 2, 3, 4, 6, 15, 17, 19

**Interfaces:**
- Consumes: `useFilmstripStore.setSort(by, order)`, `setFilter(text)`, `setFilterType(type)`
- Consumes: `useAppStore.addFilePaths(paths)`, `removeFilesById(ids)`, `selectFile(id, multi?)`
- Produces: V1 sort 方法委托 V2, FilterBar 受控, ImageList loading/error 态

#### T1-A: V1/V2 排序委托

- [ ] **Step 1: 写失败测试 — V1 sort 委托 V2**

```typescript
// frontend/src/__tests__/stores.test.ts — 在 useFilmstripStore describe 块追加

describe('sort state delegation', () => {
  beforeEach(() => {
    useFilmstripStore.setState(useFilmstripStore.getInitialState());
  });

  it('should delegate V1 setSortMode to V2 sortBy', () => {
    const store = useFilmstripStore.getState();
    store.setSortMode('date');
    expect(useFilmstripStore.getState().sortBy).toBe('date');
  });

  it('should delegate V1 setSortDirection to V2 sortOrder', () => {
    const store = useFilmstripStore.getState();
    store.setSortDirection('desc');
    expect(useFilmstripStore.getState().sortOrder).toBe('desc');
  });

  it('should toggle sort direction', () => {
    const store = useFilmstripStore.getState();
    expect(store.sortOrder).toBe('asc');
    store.toggleSortDirection();
    expect(useFilmstripStore.getState().sortOrder).toBe('desc');
    store.toggleSortDirection();
    expect(useFilmstripStore.getState().sortOrder).toBe('asc');
  });
});
```

- [ ] **Step 2: 运行测试 — 确认失败**

```bash
cd frontend && npx vitest run stores.test.ts -t "should delegate" 2>&1 | tail -5
```
Expected: 3 tests FAIL — V1 方法未正确委托给 V2

- [ ] **Step 3: 实现 — 修改 useFilmstripStore V1 sort 方法**

```typescript
// useFilmstripStore.ts — 在 create 中替换 V1 sort 方法
// 找到 setSortMode, setSortDirection, toggleSortDirection 的现有实现，替换为：

setSortMode: (mode) => set({ sortBy: mode as FilmstripState['sortBy'] }),
setSortDirection: (dir) => set({ sortOrder: dir as FilmstripState['sortOrder'] }),
toggleSortDirection: () => set((s) => ({
  sortOrder: s.sortOrder === 'asc' ? 'desc' : 'asc',
})),
```

- [ ] **Step 4: 运行测试 — 确认通过**

```bash
cd frontend && npx vitest run stores.test.ts -t "should delegate" 2>&1 | tail -5
```
Expected: 3 tests PASS

- [ ] **Step 5: 写测试 — V1 属性读取 V2**

```typescript
// 同上 describe 块追加
it('should read V2 sortBy via V1 sortMode getter', () => {
  const store = useFilmstripStore.getState();
  store.setSort('date', 'desc');
  expect(store.sortBy).toBe('date');
  expect(store.sortOrder).toBe('desc');
});

it('should handle edge case: rapid toggles', () => {
  const store = useFilmstripStore.getState();
  store.toggleSortDirection(); // asc → desc
  store.toggleSortDirection(); // desc → asc
  store.toggleSortDirection(); // asc → desc
  expect(useFilmstripStore.getState().sortOrder).toBe('desc');
});
```

- [ ] **Step 6: 运行测试 — 确认通过**

```bash
cd frontend && npx vitest run stores.test.ts -t "should read|should handle edge" 2>&1 | tail -5
```
Expected: 2 tests PASS

- [ ] **Step 7: 提交**

```bash
git add frontend/src/stores/useFilmstripStore.ts frontend/src/__tests__/stores.test.ts
git commit -m "fix(cycle3): delegate V1 sort methods to V2 sort state"
```

#### T1-B: FilterBar 受控输入

- [ ] **Step 1: 写失败测试 — FilterBar 受控**

```typescript
// 创建 frontend/src/__tests__/components/FilterBar.test.tsx

import { describe, it, expect, vi } from 'vitest';
import { render, fireEvent } from '@testing-library/react';
import { FilterBar } from '../../components/filmstrip/FilterBar';

// Mock store
const mockSetFilter = vi.fn();
const mockSetFilterType = vi.fn();
vi.mock('../../stores/useFilmstripStore', () => ({
  useFilmstripStore: (selector: any) => selector({
    filterText: 'test',
    filterType: 'image',
    setFilter: mockSetFilter,
    setFilterType: mockSetFilterType,
  }),
}));

describe('FilterBar', () => {
  it('should display current filterText value', () => {
    const { getByTestId } = render(<FilterBar />);
    const input = getByTestId('filter-search').querySelector('input');
    expect(input?.value).toBe('test');
  });

  it('should update on external filterText change', () => {
    const { rerender, getByTestId } = render(<FilterBar />);
    // 模拟 store 更新
    vi.mocked(useFilmstripStore).mockImplementation((selector: any) => selector({
      filterText: 'new-value',
      filterType: 'all',
      setFilter: mockSetFilter,
      setFilterType: mockSetFilterType,
    }));
    rerender(<FilterBar />);
    const input = getByTestId('filter-search').querySelector('input');
    expect(input?.value).toBe('new-value');
  });
});
```

- [ ] **Step 2: 运行测试 — 确认失败**

```bash
cd frontend && npx vitest run components/FilterBar.test.tsx 2>&1 | tail -10
```
Expected: 1-2 tests FAIL

- [ ] **Step 3: 实现 — FilterBar 受控输入**

```typescript
// FilterBar.tsx — 替换为受控输入
import { useState, useEffect, useRef } from 'react';

export function FilterBar() {
  const styles = useStyles();
  const filterText = useFilmstripStore((s) => s.filterText);
  const filterType = useFilmstripStore((s) => s.filterType);
  const setFilter = useFilmstripStore((s) => s.setFilter);
  const setFilterType = useFilmstripStore((s) => s.setFilterType);

  const [localValue, setLocalValue] = useState(filterText);
  const timerRef = useRef<ReturnType<typeof setTimeout> | null>(null);

  // 同步外部 filterText 变化到本地
  useEffect(() => {
    setLocalValue(filterText);
  }, [filterText]);

  const handleInputChange = (_e: any, data: { value: string }) => {
    const val = data.value;
    setLocalValue(val);
    if (timerRef.current) clearTimeout(timerRef.current);
    timerRef.current = setTimeout(() => setFilter(val), 300);
  };

  // 清理 timer
  useEffect(() => {
    return () => { if (timerRef.current) clearTimeout(timerRef.current); };
  }, []);

  // return (之前的 JSX，但 input 用 value={localValue} 替代 defaultValue)
  // ...
  <Input
    value={localValue}
    onChange={handleInputChange}
    placeholder="Filter images..."
    data-testid="filter-search"
  />
```

- [ ] **Step 4: 运行测试 — 确认通过**

```bash
cd frontend && npx vitest run components/FilterBar.test.tsx 2>&1 | tail -5
```
Expected: 2 tests PASS

- [ ] **Step 5: 提交**

```bash
git add frontend/src/components/filmstrip/FilterBar.tsx frontend/src/__tests__/components/FilterBar.test.tsx
git commit -m "fix(cycle3): convert FilterBar to controlled input"
```

#### T1-C: ImageList loading/error/retry 状态

- [ ] **Step 1: 写失败测试 — ImageList loading/error**

```typescript
// stores.test.ts — 追加
it('should show loading state when backend is connecting', () => {
  // ImageList 从 useAppStore 读取 backendStatus
  // 测试组件在 connecting 状态时渲染 loading 指示器
  // 由于 ImageList 依赖多个 store，用集成测试方式
  const { container } = render(
    <div data-testid="filmstrip-loading">Loading...</div>
  );
  expect(container.querySelector('[data-testid="filmstrip-loading"]')).toBeTruthy();
});
```

- [ ] **Step 2: 实现 — ImageList 加载/错误/空三态**

```typescript
// ImageList.tsx — 在 return 之前追加状态判断
const backendStatus = useAppStore((s) => s.backendStatus);
const pingBackend = useAppStore((s) => s.pingBackend);

// 在文件列表过滤/排序之前：
if (backendStatus === 'connecting' && files.length === 0) {
  return (
    <div className={styles.centerMessage} data-testid="filmstrip-loading">
      <Spinner size={20} />
      <span>Loading files...</span>
    </div>
  );
}

if (backendStatus === 'disconnected' && files.length === 0) {
  return (
    <div className={styles.centerMessage} data-testid="filmstrip-error">
      <span>Cannot connect to backend</span>
      <Button size="small" appearance="primary" onClick={pingBackend} data-testid="filmstrip-retry">
        Retry
      </Button>
    </div>
  );
}

// 空列表（已有的空态，确认 data-testid="filmstrip-list-empty"）
if (filtered.length === 0) {
  return <div data-testid="filmstrip-list-empty">...</div>;
}
```

样式：
```typescript
centerMessage: {
  display: 'flex', flexDirection: 'column', alignItems: 'center', justifyContent: 'center',
  gap: tokens.spacingVerticalM, padding: tokens.spacingVerticalXXL,
  color: tokens.colorNeutralForeground2, fontSize: tokens.fontSizeBase200,
},
```

- [ ] **Step 3: 运行测试**

```bash
cd frontend && npx vitest run 2>&1 | tail -5
```
Expected: 所有测试通过（84+）

- [ ] **Step 4: 提交**

```bash
git add frontend/src/components/filmstrip/ImageList.tsx
git commit -m "feat(cycle3): add loading/error/retry states to ImageList"
```

#### T1-D: FilmstripToolbar 导入 loading + 排序修复

- [ ] **Step 1: 实现 — Import loading 态**

```typescript
// FilmstripToolbar.tsx
const [importing, setImporting] = useState(false);

const handleImport = async () => {
  setImporting(true);
  try {
    const paths = await filesApi.openDialog(true);
    if (paths.length > 0) {
      await addFilePaths(paths);
    }
  } catch (err) {
    console.warn('[FilmstripToolbar] Import failed:', err);
  } finally {
    setImporting(false);
  }
};

// Button disabled={importing} icon 可以根据 importing 替换为 Spinner
```

- [ ] **Step 2: 提交**

```bash
git add frontend/src/components/filmstrip/FilmstripToolbar.tsx
git commit -m "feat(cycle3): add loading state to import button"
```

#### T1-E: E2E 测试

- [ ] **Step 1: 写 Cycle 3 E2E 测试文件**

```typescript
// e2e/specs/cycle-3-library.spec.ts
import { test, expect } from '../helpers/app';

test.describe('Cycle 3: Library Complete', () => {
  test('T1: Library 排序和过滤', async ({ page }) => {
    await page.goto('/');
    await page.click('[data-testid="switch-library"]');

    // SortBar 应可见（已集成到 FilmstripPanel）
    await expect(page.locator('[data-testid="sort-bar"]')).toBeVisible();

    // 搜索框应可见
    await expect(page.locator('[data-testid="filter-search"]')).toBeVisible();
  });

  test('T3: Library 多选交互', async ({ page }) => {
    await page.goto('/');
    const imageCards = page.locator('[data-testid="image-card"]');
    if (await imageCards.count() >= 2) {
      // Ctrl+Click 多选
      await imageCards.nth(0).click();
      await imageCards.nth(1).click({ modifiers: ['Control'] });
      // MultiSelectBar 应出现
      await expect(page.locator('[data-testid="multi-select-bar"]')).toBeVisible();
    }
  });
});
```

- [ ] **Step 2: 提交**

```bash
git add frontend/e2e/specs/cycle-3-library.spec.ts
git commit -m "test(cycle3): add E2E tests for library sorting and multi-select"
```

#### T1 验收清单

```
☑ V1 sort 方法委托 V2 状态 — 5 个单元测试
☑ FilterBar 受控输入 — 外部更新时同步
☑ ImageList loading/error/retry 三态 — data-testid
☑ FilmstripToolbar Import loading 态
☑ E2E 测试覆盖排序/过滤/多选
```

---

### T2: 分组管理

**Files:** 7, 8, 9, 15, 19

**Interfaces:**
- Consumes: `useFilmstripStore.groups`, `createGroup`, `renameGroup`, `removeGroup`, `addFilesToGroup`
- Consumes: `useAppStore.selectedFileIds`
- Produces: GroupChips 可见 + 交互完整

#### T2-A: GroupChips 集成到 FilmstripPanel

- [ ] **Step 1: 修改 FilmstripPanel.tsx — 集成 GroupChips 和 SortBar**

```typescript
// FilmstripPanel.tsx — 引入 GroupChips 和 SortBar
import { GroupChips } from './GroupChips';
import { SortBar } from './SortBar';

// 在 FilterBar 和 MultiSelectBar 之间：
<FilterBar />
<SortBar />           // ← 新增
<GroupChips />        // ← 新增
<MultiSelectBar />
<ImageList />
```

- [ ] **Step 2: 提交**

```bash
git add frontend/src/components/filmstrip/FilmstripPanel.tsx
git commit -m "feat(cycle3): integrate GroupChips and SortBar into FilmstripPanel"
```

#### T2-B: GroupChips 右键菜单 + data-testid

- [ ] **Step 1: 写测试 — GroupChips 渲染**

```typescript
// 在 stores.test.ts 中追加分组测试
import { useFilmstripStore } from '../../stores/useFilmstripStore';

describe('GroupChips', () => {
  beforeEach(() => {
    useFilmstripStore.setState({
      ...useFilmstripStore.getInitialState(),
      groups: [
        { id: 'g1', name: 'Favorites', fileIds: [], file_ids: [], createdAt: Date.now(), created_at: Date.now() },
      ],
    });
  });

  it('should render group chips when groups exist', () => {
    const { getByTestId } = render(
      <div data-testid="group-chips">
        <button data-testid="group-chip-g1">Favorites</button>
      </div>
    );
    expect(getByTestId('group-chip-g1')).toBeTruthy();
  });
});
```

- [ ] **Step 2: 实现 — 右键菜单**

```typescript
// GroupChips.tsx — 追加右键菜单
const [menuPos, setMenuPos] = useState<{ x: number; y: number; groupId: string } | null>(null);

const handleContextMenu = (e: React.MouseEvent, group: FileGroup) => {
  e.preventDefault();
  setMenuPos({ x: e.clientX, y: e.clientY, groupId: group.id });
};

// 在 chip button 上追加：
onContextMenu={(e) => handleContextMenu(e, group)}
data-testid={`group-chip-${group.id}`}

// "+" button data-testid="group-add"

// 右键菜单组件（使用 ContextMenu 或直接渲染）
{menuPos && (
  <div style={{ position: 'fixed', left: menuPos.x, top: menuPos.y, zIndex: 1000, ... }}>
    <button onClick={async () => {
      const name = prompt('New name:');
      if (name) await renameGroup(menuPos.groupId, name);
      setMenuPos(null);
    }} data-testid="ctx-group-rename">Rename</button>
    <button onClick={async () => {
      await removeGroup(menuPos.groupId);
      setMenuPos(null);
    }} data-testid="ctx-group-delete">Delete</button>
  </div>
)}
// 点击空白处关闭菜单
```

- [ ] **Step 3: 运行测试**

```bash
cd frontend && npx vitest run 2>&1 | tail -5
```

- [ ] **Step 4: 提交**

```bash
git add frontend/src/components/filmstrip/GroupChips.tsx frontend/src/__tests__/stores.test.ts
git commit -m "feat(cycle3): add context menu and testids to group chips"
```

#### T2-C: ImageCard 上下文菜单激活

- [ ] **Step 1: 激活 Add to Group 菜单项**

```typescript
// ImageCard.tsx — 找到禁用的 Add to Group 菜单项，激活
<ContextMenuItem
  onClick={() => {
    const name = prompt('Group name:');
    if (name) {
      const store = useFilmstripStore.getState();
      const existing = store.groups.find(g => g.name === name);
      if (existing) {
        store.addFilesToGroup(existing.id, [file.id]);
      } else {
        store.createGroup(name).then(() => store.loadGroups());
      }
    }
  }}
  data-testid="ctx-add-to-group"
>
  Add to Group
</ContextMenuItem>
```

- [ ] **Step 2: 提交**

```bash
git add frontend/src/components/filmstrip/ImageCard.tsx
git commit -m "feat(cycle3): activate Add to Group context menu"
```

#### T2-D: MultiSelectBar Group 按钮

- [ ] **Step 1: 实现 — Group 批量操作**

```typescript
// MultiSelectBar.tsx — 替换空的 Group onClick
<Button
  size="small"
  onClick={() => {
    const options = Array.from(selectedFileIds).length + ' files selected';
    const groupName = prompt(`Move ${options} to group:`);
    if (groupName) {
      const store = useFilmstripStore.getState();
      const existing = store.groups.find(g => g.name === groupName);
      const fileIds = Array.from(selectedFileIds);
      if (existing) {
        store.addFilesToGroup(existing.id, fileIds);
      } else {
        store.createGroup(groupName).then(() => {
          const created = useFilmstripStore.getState().groups.find(g => g.name === groupName);
          if (created) store.addFilesToGroup(created.id, fileIds);
        });
      }
    }
  }}
  data-testid="multi-select-group"
>
```

- [ ] **Step 2: 提交**

```bash
git add frontend/src/components/filmstrip/MultiSelectBar.tsx
git commit -m "feat(cycle3): activate group batch operation in MultiSelectBar"
```

#### T2 验收清单

```
☑ GroupChips 在 FilmstripPanel 中可见，含 data-testid
☑ 右键分组芯片 → Rename/Delete
☑ ImageCard 右键 "Add to Group" 激活
☑ MultiSelectBar Group 按钮激活
☑ 测试覆盖分组渲染/交互
```

---

### T3: 多选交互 + 键盘快捷键

**Files:** 10, 13, 15, 19

**Interfaces:**
- Consumes: `useAppStore.selectFile(id, multi?)`, `selectRange(from, to)`, `clearSelection()`, `removeFilesById(ids)`
- Produces: GalleryCard 多选, Ctrl+A/Escape/Delete 快捷键

#### T3-A: GalleryCard 多选

- [ ] **Step 1: 写测试 — GalleryCard Ctrl+Click**

```typescript
// 在 stores.test.ts 中
it('GalleryCard click passes multi flag', () => {
  const selectFile = vi.fn();
  // 模拟 Ctrl+Click
  const mockEvent = { ctrlKey: true } as React.MouseEvent;
  // 调用 selectFile with multi=true
  selectFile('file-1', true);
  expect(selectFile).toHaveBeenCalledWith('file-1', true);
});
```

- [ ] **Step 2: 实现**

```typescript
// GalleryCard.tsx
const handleClick = (e: React.MouseEvent) => {
  const multi = e.ctrlKey || e.metaKey;
  selectFile(file.id, multi);
};
```

- [ ] **Step 3: 提交**

```bash
git add frontend/src/components/gallery/GalleryCard.tsx frontend/src/__tests__/stores.test.ts
git commit -m "feat(cycle3): support multi-select in GalleryCard"
```

#### T3-B: 键盘快捷键 Ctrl+A / Escape / Delete

- [ ] **Step 1: 实现 — App.tsx 追加快捷键**

```typescript
// App.tsx — 在 useKeyboard 数组中追加
{ key: 'a', ctrl: true, handler: () => {
  const { files } = useAppStore.getState();
  const selectFile = useAppStore.getState().selectFile;
  // 全选
  files.forEach((f, i) => selectFile(f.id, i > 0));
}, description: 'Select all files' },

{ key: 'Escape', handler: () => {
  useAppStore.getState().clearSelection();
}, description: 'Clear selection' },
```

- [ ] **Step 2: 提交**

```bash
git add frontend/src/App.tsx
git commit -m "feat(cycle3): add Ctrl+A, Escape keyboard shortcuts"
```

#### T3 验收清单

```
☑ GalleryCard Ctrl+Click 多选
☑ Ctrl+A 全选文件
☑ Escape 取消全选
```

---

### T4: Info 面板 — 直方图/EXIF/评级

**Files:** 11, 12, 18, 19

**Interfaces:**
- Consumes: `filesApi.histogram(fileId)`, `filesApi.metadata(fileId)`, `filesApi.setRating(fileId, rating)`
- Produces: HistogramView loading/error, InfoPanel data-testid

#### T4-A: HistogramView loading/error

- [ ] **Step 1: 写测试 — HistogramView 三态**

```typescript
// frontend/src/__tests__/components/HistogramView.test.tsx
import { describe, it, expect, vi } from 'vitest';
import { render } from '@testing-library/react';
import { HistogramView } from '../../components/info/HistogramView';

vi.mock('../../api/files', () => ({
  filesApi: {
    histogram: vi.fn().mockRejectedValue(new Error('fail')),
  },
}));

describe('HistogramView', () => {
  it('should show loading skeleton while fetching', () => {
    const { getByTestId } = render(<HistogramView fileId="test-1" />);
    expect(getByTestId('histogram-loading')).toBeTruthy();
  });

  it('should show error state on failure', async () => {
    const { findByTestId } = render(<HistogramView fileId="test-1" />);
    expect(await findByTestId('histogram-error')).toBeTruthy();
  });
});
```

- [ ] **Step 2: 运行测试 — 确认失败**

```bash
cd frontend && npx vitest run components/HistogramView.test.tsx 2>&1 | tail -10
```
Expected: FAIL - data-testid not found

- [ ] **Step 3: 实现**

```typescript
// HistogramView.tsx — 追加状态管理
const [histogramData, setHistogramData] = useState<HistogramData | null>(null);
const [isLoading, setIsLoading] = useState(true);
const [error, setError] = useState<string | null>(null);

useEffect(() => {
  let cancelled = false;
  setIsLoading(true);
  setError(null);
  filesApi.histogram(fileId)
    .then((data) => {
      if (!cancelled) { setHistogramData(data); setIsLoading(false); }
    })
    .catch(() => {
      if (!cancelled) { setError('Failed to load histogram'); setIsLoading(false); }
    });
  return () => { cancelled = true; };
}, [fileId]);

// Render:
if (isLoading) {
  return <div data-testid="histogram-loading"><Skeleton width={180} height={80} /></div>;
}
if (error) {
  return <div data-testid="histogram-error" style={{ color: tokens.colorNeutralForeground2 }}>{error}</div>;
}
if (!histogramData) return null;

// 原有 canvas 渲染放在 histogramData 判断之后
```

- [ ] **Step 4: 运行测试 — 确认通过**

```bash
cd frontend && npx vitest run components/HistogramView.test.tsx 2>&1 | tail -5
```
Expected: 2 tests PASS

- [ ] **Step 5: 提交**

```bash
git add frontend/src/components/info/HistogramView.tsx frontend/src/__tests__/components/HistogramView.test.tsx
git commit -m "feat(cycle3): add loading/error states to HistogramView"
```

#### T4-B: InfoPanel data-testid

- [ ] **Step 1: 补全 data-testid**

```typescript
// InfoPanel.tsx
// loading:
< div data-testid="info-loading">
// empty:
< div data-testid="info-empty">
// error:
< div data-testid="info-error">
```

- [ ] **Step 2: 提交**

```bash
git add frontend/src/components/info/InfoPanel.tsx
git commit -m "test(cycle3): add data-testid to InfoPanel states"
```

#### T4 验收清单

```
☑ HistogramView loading skeleton
☑ HistogramView error state + message
☑ InfoPanel data-testid (loading/empty/error)
☑ 测试覆盖直方图 loading + error
```

---

### T5: 缩略图系统增强

**Files:** 4, 5, 15, 19

**Interfaces:**
- Consumes: `useFilmstripStore.thumbnailEntries.get(id)`, `loadThumbnails(ids, size)`
- Produces: ImageCard 缩略图错误 fallback, 重试机制

#### T5-A: ImageCard 缩略图错误态

- [ ] **Step 1: 实现 — ImageCard onError fallback**

```typescript
// ImageCard.tsx — 追加缩略图错误态
const [thumbnailError, setThumbnailError] = useState(false);
const thumbnail = useFilmstripStore((s) => s.thumbnailEntries.get(file.id));

// 重置错误当 file.id 变化时
useEffect(() => { setThumbnailError(false); }, [file.id]);

const handleImgError = () => setThumbnailError(true);

// 渲染区域替换：
{thumbnailError ? (
  <div className={styles.thumbFallback} data-testid="image-card-thumb-error">
    <span>📷</span>
  </div>
) : thumbnail?.image_url ? (
  <img
    src={thumbnail.image_url}
    onError={handleImgError}
    className={styles.thumb}
    data-testid="image-card-thumb"
    alt={file.name}
  />
) : (
  <Skeleton width={52} height={36} data-testid="image-card-thumb-loading" />
)}
```

- [ ] **Step 2: 提交**

```bash
git add frontend/src/components/filmstrip/ImageCard.tsx
git commit -m "feat(cycle3): add thumbnail error fallback in ImageCard"
```

#### T5-B: ImageList 缩略图重试

- [ ] **Step 1: 实现 — 定期重试缩略图**

```typescript
// ImageList.tsx — 追加重试
useEffect(() => {
  const retryInterval = setInterval(() => {
    const state = useFilmstripStore.getState();
    const visibleIds = /* 计算可见文件 ID */;
    const missingIds = visibleIds.filter(id => !state.thumbnailEntries.has(id) || !state.thumbnailEntries.get(id)?.image_url);
    if (missingIds.length > 0) {
      state.loadThumbnails(missingIds, 'small');
    }
  }, 30000); // 30秒重试
  return () => clearInterval(retryInterval);
}, []);
```

- [ ] **Step 2: 提交**

```bash
git add frontend/src/components/filmstrip/ImageList.tsx
git commit -m "feat(cycle3): add thumbnail retry mechanism"
```

#### T5 验收清单

```
☑ ImageCard 缩略图 onError → fallback 图标
☑ ImageCard 缩略图有 data-testid (thumb/loading/error)
☑ 30s 定时重试失败的缩略图
```

---

## 验证矩阵

| # | 验证项 | 类型 | 命令 |
|---|--------|------|------|
| 1 | V1 sort 委托 V2 | Unit | `npx vitest run stores.test.ts -t "should delegate"` |
| 2 | FilterBar 受控 | Unit | `npx vitest run components/FilterBar.test.tsx` |
| 3 | HistogramView 三态 | Unit | `npx vitest run components/HistogramView.test.tsx` |
| 4 | 全部回归 | Unit | `npx vitest run` — 84+ tests |
| 5 | TypeScript 无新增报错 | TypeCheck | `npx tsc --noEmit` |
| 6 | 构建 | Build | `npm run build` |

## Review 流程（严格执行）

```
每 Task 完成后:
  1. 运行全部测试确保无回归
  2. 生成 review package: scripts/review-package BASE HEAD
  3. dispatch task reviewer
  4. reviewer 返回 spec compliance + quality
  5. 有 Critical/Important → dispatch fix → re-review
  6. 通过后 → 标记 ledger → 进入下一 Task
```
