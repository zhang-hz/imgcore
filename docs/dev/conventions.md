# 代码规范

本文档定义 imgcore 项目的代码规范，涵盖 Rust 和 TypeScript 命名约定、Git 提交信息规范、代码审查标准等。所有贡献者应遵守这些约定以保持代码库的一致性和可维护性。

## 命名约定

```mermaid
flowchart LR
    subgraph Rust[Rust 命名]
        A1["snake_case<br/>函数、变量、模块、字段"]
        A2["UpperCamelCase<br/>类型、trait、enum 变体"]
        A3["SCREAMING_SNAKE_CASE<br/>常量、静态变量"]
        A4["lowercase<br/>crate 名、目录名"]
    end
    subgraph TypeScript[TypeScript 命名]
        B1["camelCase<br/>变量、函数、方法、属性"]
        B2["PascalCase<br/>类、接口、类型、组件"]
        B3["UPPER_CASE<br/>环境变量、枚举常量值"]
        B4["kebab-case<br/>文件名（.ts/.tsx）"]
    end
    subgraph Common[通用]
        C1["有意义的英文名<br/>避免缩写（除非行业标准）"]
        C2["自文档化<br/>名称表达意图而非实现"]
        C3["一致性<br/>类似概念用类似名称"]
    end
```

### Rust 命名规范

Rust 代码遵循 [Rust API Guidelines](https://rust-lang.github.io/api-guidelines/) 和标准 Rust 命名约定（[RFC 430](https://rust-lang.github.io/rfcs/0430-final-naming-conventions.html)）。

| 类别 | 约定 | 示例 |
|------|------|------|
| 类型 (struct / enum / union) | `UpperCamelCase` | `FileEntry`, `ProcessingMode` |
| Trait | `UpperCamelCase` | `Operator`, `Serializable` |
| Enum 变体 | `UpperCamelCase` | `Status::Completed`, `Status::Failed` |
| 函数 / 方法 | `snake_case` | `process_file()`, `get_metadata()` |
| 变量 / 字段 | `snake_case` | `file_path`, `buffer_size` |
| 常量 | `SCREAMING_SNAKE_CASE` | `MAX_BATCH_SIZE`, `DEFAULT_QUALITY` |
| 静态变量 | `SCREAMING_SNAKE_CASE` | `GLOBAL_CACHE` |
| 模块 | `snake_case` (目录/文件匹配) | `imgcore_dag::executor` |
| Crate 名 | `lowercase` (必要时用 `-`) | `imgcore-dag`, `imgcore-buffer` |
| 生命周期参数 | 单大写字母 | `'a`, `'b` |
| 泛型类型参数 | 描述性 UpperCamelCase | `T`, `E`, `Output`, `NodeId` |
| 内部可变容器 | `RefCell` / `Mutex` / `RwLock` | 根据并发需求选择 |

#### 额外约定

1. **避免不必要的缩写**：`process_file` 而非 `proc_fl`，`buffer_size` 而非 `buf_sz`。例外：行业标准缩写（`html`, `url`, `http`, `tcp`, `id`）仍为小写。
2. **getter 方法名**：Rust 中 getter 通常省略 `get_` 前缀，直接以字段名命名（`fn file_path(&self) -> &str`）。但如果函数有计算开销，使用 `get_` 前缀（`fn get_thumbnail(&self) -> Result<&Thumbnail>`）。
3. **setter 方法名**：使用 `set_` 前缀（`fn set_file_path(&mut self, path: String)`）。
4. **转换方法**：遵循 Rust 标准：`From<T>` / `Into<T>` trait、`as_` 前缀（零成本转换）、`to_` 前缀（有成本转换）、`into_` 前缀（消耗 self 的转换）。
5. **模块文件组织**：每个 crate 的模块文件名应与模块名一致。大型模块拆分为子模块（如 `executor.rs` + `executor/`）。

### TypeScript / React 命名规范

| 类别 | 约定 | 示例 |
|------|------|------|
| 接口 / 类型 | `PascalCase` | `FileEntry`, `PipelineState` |
| 枚举 | `PascalCase` (名称) + `PascalCase` (值) | `Mode.Edit` |
| 函数 / 变量 | `camelCase` | `processFiles()`, `activeFileId` |
| React 组件 | `PascalCase` | `PluginBrowser`, `DagNode` |
| 文件名 (组件) | `PascalCase.tsx` | `PluginBrowser.tsx` |
| 文件名 (工具) | `camelCase.ts` | `schemaToWidget.ts` |
| 文件名 (Store) | `camelCase` | `useAppStore.ts` |
| 常量 (本地) | `UPPER_CASE` | `DEFAULT_THUMB_SIZE` |
| 常量 (导出) | `camelCase` | `export const defaultConfig` |
| CSS 类名 | `kebab-case` | `.plugin-card`, `.dag-edge` |
| 环境变量 | `UPPER_CASE` | `VITE_API_URL`, `TAURI_DEBUG` |

#### 文件命名约定

```
frontend/src/
├── components/
│   ├── plugin-browser/          # 目录名：kebab-case
│   │   ├── PluginBrowser.tsx    # 组件文件：PascalCase.tsx
│   │   ├── PluginCard.tsx
│   │   ├── PluginSearch.tsx
│   │   └── index.ts            # 重导出文件：index.ts
│   ├── pipeline/
│   │   ├── PipelineEditor.tsx
│   │   ├── DagNode.tsx
│   │   ├── DagEdge.tsx
│   │   ├── PipelineToolbar.tsx
│   │   └── index.ts
├── stores/
│   ├── useAppStore.ts          # Zustand store：useXxxStore.ts
│   ├── usePipelineStore.ts
├── types/
│   ├── image.ts                # 类型定义文件
│   ├── pipeline.ts
│   ├── schema.ts
├── utils/
│   ├── logger.ts               # 工具函数：camelCase.ts
│   ├── format.ts
```

#### React 组件规范

1. **函数组件**：始终使用函数组件和 Hooks，不使用 class 组件。
2. **Props 接口**：每个组件的 props 命名为 `XxxProps`，与组件同文件：

```tsx
// 在 PluginCard.tsx 中
export interface PluginCardProps {
  plugin: PluginEntry;
  isActive: boolean;
  onSelect: (id: string) => void;
}

export const PluginCard: React.FC<PluginCardProps> = ({ plugin, isActive, onSelect }) => {
  // ...
};
```

3. **导出**：主组件默认导出，辅助类型和子组件具名导出。
4. **State 管理**：跨组件共享状态使用 Zustand store，局部 UI 状态使用 `useState`/`useReducer`。

### 目录结构约定

```
crates/imgcore-xxx/
├── Cargo.toml
├── src/
│   ├── lib.rs          # crate 根模块
│   ├── mod.rs 或同名子模块
│   ├── tests/          # 集成测试（可选）
├── tests/              # 集成测试（可选）
```

## Conventional Commits

所有 Git 提交信息必须遵循 [Conventional Commits 1.0](https://www.conventionalcommits.org/) 规范。

### 格式

```
<type>(<scope>): <description>

[optional body]

[optional footer(s)]
```

### Type

| Type | 用途 | 发布语义 |
|------|------|---------|
| `feat` | 新功能 | MINOR |
| `fix` | 错误修复 | PATCH |
| `refactor` | 代码重构（不修复 bug 也不添加功能） | — |
| `test` | 添加或修改测试 | — |
| `docs` | 仅文档变更 | — |
| `chore` | 构建过程、工具、依赖 | — |
| `perf` | 性能优化 | PATCH |
| `style` | 代码风格（格式化、分号等） | — |
| `ci` | CI 配置变更 | — |
| `revert` | 回退之前的提交 | — |

### Scope

可选的 scope 表示提交影响的范围：

| Scope | 对应模块 | 示例 |
|-------|---------|------|
| `dag` | DAG 执行引擎 | `feat(dag): 添加拓扑排序缓存` |
| `state` | 项目状态管理 | `fix(state): 修复加载时状态不一致` |
| `tui` | TUI/Tauri 集成 | `feat(tui): 添加键盘快捷键` |
| `frontend` | React 前端 | `feat(frontend): 添加缩略图面板` |
| `ops` | 图像处理算子 | `feat(ops): 添加色彩平衡算子` |
| `schema` | 参数 Schema | `docs(schema): 更新内置算子文档` |
| `io` | 文件 I/O | `fix(io): 处理 RAW 解码 OOM` |
| `ci` | CI 配置 | `ci: 添加 Windows CI 矩阵` |
| `deps` | 依赖更新 | `chore(deps): 升级 tracing 到 0.1.40` |

### 编写建议

#### 好的提交信息

```
feat(dag): 添加基于 LRU 的节点缓存

缓存最近访问的 DAG 节点计算结果，减少重复计算。
对于包含 20+ 节点的流水线可减少 40% 处理时间。

Closes #123
```

```
fix(io): 正确处理解码失败时的文件句柄关闭

当 libraw 解码失败时，文件句柄未正确关闭，
导致"打开文件过多"错误。

Fixes #456
```

```
refactor(state): 将持久化逻辑抽离为独立模块

将项目文件的保存/加载逻辑从 state.rs 移动到
persistence.rs，降低模块耦合度。
```

```
docs: 添加 imgcore-dag 架构设计文档

包含 DAG 执行器的数据流图和调度策略说明。
```

#### 不好的提交信息

```
update code
```

```
fix bug
```

```
WIP
```

```
refactor stuff and fix things
```

### 特殊情况

1. **WIP 提交**：开发中的 WIP 提交在最终合并前应通过 `rebase -i` 压缩（squash）为语义提交。
2. **Merge 提交**：Squash Merge 到 main 后，main 上的提交记录是线性且干净的——每个合并的 PR 产生一个提交。
3. **Fixup 提交**：使用 `git commit --fixup=<sha>` 标记后续修正，然后通过 `git rebase -i --autosquash` 合并。

## 代码审查清单

### 通用检查

每次代码审查应检查以下项目：

#### 正确性

- [ ] 代码是否实现了预期功能？有无遗漏边缘情况？
- [ ] 错误处理是否完备？错误路径是否被静默忽略？
- [ ] 并发访问是否存在数据竞争？共享状态是否被适当保护？
- [ ] 是否存在未处理的位置（`unwrap()`、`expect()`、未处理的 `Result`）？
- [ ] 数值计算是否存在溢出、除零、精度损失？

#### 安全性

- [ ] 是否使用了 `unsafe` 代码？如果是，是否有 Safety 注释说明前置条件？
- [ ] `unsafe` 块是否尽可能小（最小的代码量）？
- [ ] `#![deny(unsafe_op_in_unsafe_fn)]` 是否生效？

#### 可维护性

- [ ] 代码是否自文档化？复杂逻辑是否有注释说明意图？
- [ ] 公共 API 是否有 Rustdoc 注释或 JSDoc 注释？
- [ ] 是否存在不必要的代码重复？是否可以提取为公共函数/trait？
- [ ] 函数是否过长（建议不超过 50 行）？是否违反单一职责原则？
- [ ] 魔法数字是否被替换为具名常量？
- [ ] 是否引入了不必要的依赖？

#### 性能

- [ ] 是否存在不必要的堆分配（`String`、`Vec` 可通过借用避免）？
- [ ] 热点路径中是否避免使用昂贵的操作？
- [ ] 是否考虑缓存策略？缓存失效逻辑是否正确？
- [ ] 大对象是否通过引用传递而非克隆？

#### 测试覆盖

- [ ] 新功能是否包含单元测试？
- [ ] 边界条件（空输入、最大值、最小值）是否被测试？
- [ ] 错误路径（网络超时、解码失败、文件不存在）是否被测试？
- [ ] 是否添加了针对 bug 修复的回归测试？
- [ ] 前端组件是否有渲染测试和交互测试？

#### 日志与可观测性

- [ ] 关键事件（打开文件、处理完成、错误发生）是否有 Info/Error 日志？
- [ ] 日志是否使用结构化字段而非字符串拼接？
- [ ] 敏感信息（密码、Token、文件全路径）是否被记录？应避免。
- [ ] 高频循环中是否使用了适当的日志级别（debug/trace）而非 info？

### Rust 代码特殊检查

- [ ] 是否遵循 Rust 命名约定（snake_case、CamelCase）？
- [ ] 是否遵守 Rust 2018/2021 edition 的模块系统？（`mod.rs` 不再是推荐方式）
- [ ] 是否实现了适当的 trait（`Debug`、`Clone`、`Default`、`PartialEq`）？
- [ ] Error 类型是否实现了 `std::error::Error` trait？（使用 `thiserror` 派生）
- [ ] 公共结构体的字段是否私有？是否通过 getter 暴露？
- [ ] 是否使用 `#[must_use]` 标注可能被忽略的重要返回值？
- [ ] 是否避免在包里暴露过多公共项（最小化公共 API）？

### TypeScript / React 代码特殊检查

- [ ] 是否定义了 TypeScript 类型而非使用 `any`？
- [ ] 组件是否使用 `React.FC<Props>` 类型标注？
- [ ] Effect 的依赖数组是否正确？是否存在无限重渲染循环？
- [ ] Store 更新是否通过 Zustand action 而非直接修改 state？
- [ ] 是否处理了组件的卸载（清理定时器、取消订阅）？
- [ ] 是否避免内联函数和对象作为 props（导致不必要的重渲染）？
- [ ] CSS 是否使用主题变量而非硬编码颜色值？
- [ ] 是否使用 `??`（nullish coalescing）而非 `||` 处理默认值？

## 文档注释规范

### Rustdoc

所有公共 API（函数、类型、trait、字段）应包含文档注释：

```rust
/// 表示单个文件条目，包含文件路径、元数据和处理状态。
///
/// `FileEntry` 是库中文件管理的基本单元。每个条目对应
/// 磁盘上的一个文件，但同一文件可以出现在多个分组中。
///
/// # 示例
///
/// ```rust
/// let entry = FileEntry::new("/photos/example.raw");
/// assert_eq!(entry.path, "/photos/example.raw");
/// ```
#[derive(Debug, Clone)]
pub struct FileEntry {
    /// 文件的唯一标识符（UUID v4）
    pub id: String,

    /// 文件的绝对路径
    pub path: PathBuf,

    /// 文件当前处理状态
    pub status: ProcessingStatus,
}
```

文档注释应包含：

1. **简述**：一行描述该 API 的用途。
2. **详述**：如果需要，详细解释行为、前提条件、副作用。
3. **示例**：展示基本的用法模式（对于公共 API 是必须的）。
4. **Panics**：列出会导致 panic 的条件。
5. **Errors**：列出可能返回的错误。
6. **Safety**：对于 unsafe 函数，说明调用者的安全责任。

### JSDoc/TSDoc

前端代码中的复杂函数和类型应有 JSDoc 注释：

```typescript
/**
 * 加载指定文件的照片元数据和缩略图。
 *
 * @param fileId - 文件的唯一标识符
 * @param options - 加载选项（如缩略图尺寸）
 * @returns 包含元数据和缩略图的对象
 * @throws 如果文件不存在或无法解码
 */
export async function loadFile(
  fileId: string,
  options?: LoadOptions,
): Promise<FileData>;
```

## 其他约定

### 编辑器配置

项目根目录的 `.editorconfig`（如已配置）应被所有编辑器遵守。推荐编辑器设置：

- **缩进**：2 空格（前端），4 空格（Rust）
- **编码**：UTF-8
- **行尾**：LF (Unix)
- **末尾空行**：保留

### 禁用 lint 的约定

```rust
// 允许 - 应该附带解释
#[allow(clippy::too_many_arguments)]
// 原因：该函数需要映射 pipeline 的所有配置参数

// 不允许 - 无解释的 disable
#[allow(clippy::cognitive_complexity)]  // ❌
```

### 测试组织

```rust
// 单元测试 - 在源文件末尾的 tests 模块中
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_process_file() {
        // ...
    }
}

// 集成测试 - 在 tests/ 目录中
// tests/integration_test.rs
```

### TODO 和 FIXME

```rust
// TODO: 在 v0.3.0 中实现批量导出功能 (#ISSUE-789)
// FIXME: 特定 RAW 文件解码失败，需要处理文件头异常 (#ISSUE-456)
// HACK: 临时绕过 libraw 的 bug，等待上游修复
// SAFETY: 此处的 transmute 是安全的因为两个类型 layout 相同
```

所有 `TODO` 和 `FIXME` 应关联 Issue 编号，避免变成永久的"技术债务标记"。

## 自动化检查

项目在 CI 和本地脚本中强制执行以下规范检查：

| 检查项 | 工具 | 触发时机 |
|--------|------|---------|
| Rust 格式化 | `cargo fmt -- --check` | check.sh step 1 |
| Rust lint | `cargo clippy -- -D warnings` | check.sh step 2 |
| TypeScript 类型检查 | `tsc --noEmit` | check.sh step 6 |
| ESLint | `npx eslint src/` | check.sh step 7 |

所有警告在 CI 中视为错误（`-D warnings`），任何未解决的警告都会导致 CI 失败。

## 下一步

- [开发工作流](./workflow) — 将规范应用到日常开发中
- [CI/CD 管道](./ci-cd) — 自动化规范检查的 CI 配置
