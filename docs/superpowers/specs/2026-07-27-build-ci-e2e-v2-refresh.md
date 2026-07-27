# 构建/CI/E2E 刷新到 V2

> **版本**: 1.0
> **状态**: 设计稿
> **最后更新**: 2026-07-27
> **基于**: GUI V2 集成设计 (2026-07-26)

---

## 目标

将项目的构建系统、CI 流水线和 E2E 测试全面刷新以匹配新的 GUI V2 前端代码。

## 工作项

### 1. 构建修复

| # | 问题 | 文件 | 修复 |
|---|------|------|------|
| 1 | `PluginDragData` 类型缺失 | `frontend/src/components/plugin-browser/PluginCard.tsx` | 添加 `export interface PluginDragData` |
| 2 | Vite 构建 chunk > 500KB | `frontend/vite.config.ts` | 添加 `manualChunks` 拆分 react/react-flow |

#### 1.1 PluginDragData 类型

```typescript
export interface PluginDragData {
  type: 'plugin'
  opId: string
  category: string
  icon: string
  displayName: string
}
```

#### 1.2 Vite manualChunks

```typescript
// vite.config.ts
build: {
  rollupOptions: {
    output: {
      manualChunks: {
        'vendor-react': ['react', 'react-dom'],
        'vendor-flow': ['@xyflow/react'],
      },
    },
  },
},
```

### 2. data-testid 注入

为 ~35 个关键组件添加 `data-testid` 属性，按域分组：

#### 框架层 (6 组件)
- `TitleBar.tsx` → `titlebar`, `app-title`, `mode-switch`, `switch-library/develop/batch`, `backend-indicator`, `settings-button`
- `StatusBar.tsx` → `status-bar`, `backend-status`, `status-mode`, `file-count`

#### 文件管理 (6 组件)
- `FilmstripPanel.tsx` → `filmstrip-panel`
- `ImageCard.tsx` → `image-card`
- `GroupChips.tsx` → `group-chips`
- `EmptyState.tsx` → `filmstrip-empty`
- `GalleryGrid.tsx` → `gallery-grid`
- `FilterBar.tsx` → `filter-search`

#### DAG 管线 (4 组件)
- `PipelineEditor.tsx` → `dag-editor`
- `PipelineToolbar.tsx` → `pipeline-toolbar`
- `DagNode.tsx` → `dag-node`
- `PipelineSaveDialog.tsx` → `pipeline-save`

#### 参数面板 (3 组件)
- `ParameterPanel.tsx` → `parameter-panel`, `params-empty`
- `ExpressionEditor.tsx` → `expression-editor`

#### 预览 (2 组件)
- `PreviewView.tsx` → `preview-canvas`, `preview-empty`

#### 批处理 (3 组件)
- `BatchQueue.tsx` → `batch-queue`, `batch-queue-empty`
- `BatchProgress.tsx` → `batch-progress`
- `BatchControls.tsx` → `batch-params`

#### 设置 (5 组件)
- `SettingsDialog.tsx` → `settings-dialog`, `settings-tab-general/backend/output/advanced`

### 3. E2E 测试更新

10 个测试文件需更新：

| 文件 | 主要变更 |
|------|---------|
| `01-app.spec.ts` | `'Edit'`→`'Develop'`, `'imgcore'`→`'PhotoPipeline'`, `switch-edit`→`switch-develop` |
| `02-file-filmstrip.spec.ts` | Filmstrip 选择器名更新 |
| `03-pipeline.spec.ts` | DAG 选择器名更新 |
| `04-params.spec.ts` | 参数面板选择器名更新 |
| `05-plugin-override.spec.ts` | 插件+覆盖选择器更新 |
| `06-batch.spec.ts` | 批处理选择器更新 |
| `07-results.spec.ts` | 导出结果流更新 |
| `08-errors.spec.ts` | 错误处理选择器更新 |
| `09-degradation.spec.ts` | 降级场景选择器更新 |
| `gui-v2.spec.ts` | 新测试对齐 V2 |

#### 主要映射变更

| 旧值 | 新值 | 原因 |
|------|------|------|
| `switch-edit` | `switch-develop` | 模式名 V1→V2 |
| `'Edit'` → `'imgcore'` | `'Develop'` → `'PhotoPipeline'` | UI 文字变更 |
| `edit-layout` | `develop-view` | 路由组件名变更 |
| `filmstrip-file-list` | `image-list` | 组件重命名 |
| `pipeline-canvas` | `dag-editor` | 组件重命名 |
| `add-to-batch` | `send-to-batch` | 操作名变更 |

### 4. CI 验证

`ci-frontend.yml` 各步骤确认：
- `npm ci` ✅ 安装新依赖 (dnd-kit)
- `npx tsc --noEmit` ✅ 修复后应通过
- `npx eslint src/` 需验证当前状态
- `npx vitest run` ✅ 当前通过 (43/43)
- `npx vite build` ✅ 修复后应通过

---

## 设计决策

| # | 决策 | 选择 |
|---|------|------|
| 1 | data-testid 命名风格 | `kebab-case`（匹配 Playwright 惯例） |
| 2 | data-testid 位置 | 在 render 返回的顶层容器 div 上 |
| 3 | E2E 选择器更新 | 批量搜索替换，保留测试逻辑结构不变 |
