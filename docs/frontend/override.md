# 四级覆盖系统

本文档定义 imgcore 前端的四级覆盖 (Override) 系统: 层级模型、UI 指示器、继承链计算和冲突显示。

## 概念总览

覆盖系统允许用户在不同层级定义参数值, 实现"预设默认 → 分组统一 → 单图微调 → 手动覆盖"的灵活编辑流程。

```mermaid
graph TB
    subgraph "四级覆盖层级"
        T["Template (模板)<br/>预设定义的默认值"]
        G["Group (分组)<br/>整组图像统一调整"]
        I["Image (单张)<br/>单张图像自定义"]
        M["Manual (手动)<br/>当前手动编辑"]
    end
    
    subgraph "优先级方向"
        DIR["箭头方向 = 优先级递增"]
    end
    
    T -->|继承| G
    G -->|继承| I
    I -->|继承| M
    M -->|最终值| E["Effective Value<br/>有效值"]
    
    subgraph "覆盖状态"
        INH["Inherited ⬜<br/>继承上层值"]
        OVR["Overridden 🟡<br/>手动覆盖"]
        EXP["Expression 🔵<br/>表达式计算"]
    end
    
    E -.-> INH
    E -.-> OVR
    E -.-> EXP
```

### 核心规则

| 规则 | 说明 |
|------|------|
| **优先级** | Manual > Image > Group > Template (从上到下优先级递减) |
| **继承** | 若高层级未设置值, 沿继承链向下取第一个显式设置的值 |
| **覆盖** | 只有当某层级显式设置了值才被视为"覆盖", 否则为"继承" |
| **表达式** | 允许用 JavaScript 表达式动态计算值, 如 `$prev * 1.5` |
| **重置** | 清除某层级的覆盖值后, 该参数恢复为继承值 |

---

## UI 指示器系统

### OverrideDot — 覆盖状态点

每个 `ParamRow` 左侧的圆形指示器, 直观显示该参数的覆盖状态。

```mermaid
graph LR
    subgraph "三种状态"
        A["⬜ Inherited<br/>灰色空心<br/>--clr-override-inherit<br/>#888"]
        B["🟡 Overridden<br/>黄色实心<br/>--clr-override-active<br/>#f1c40f"]
        C["🔵 Expression<br/>蓝色实心 + f(x)<br/>--clr-override-expression<br/>#3498db"]
    end
```

### OverrideDot 组件

```typescript
interface OverrideDotProps {
  state: 'inherited' | 'overridden' | 'expression';
  size?: 'sm' | 'md';       // sm=8px, md=12px
  onClick?: () => void;
  tooltip?: string;          // 覆盖来源说明
}
```

**视觉规格**:

| 属性 | inherited | overridden | expression |
|------|-----------|------------|------------|
| 填充 | 无 (空心) | 实心 | 实心 |
| 颜色 | `#888888` | `#f1c40f` | `#3498db` |
| 额外标记 | 无 | 无 | `f(x)` 文字 |
| 悬停提示 | "Inherited from Group" | "Overridden at Manual level" | "Expression: $val * 1.5" |

### ContextBar — 层级切换栏

位于 ParameterPanel 顶部, 显示 4 个层级按钮供用户切换当前编辑层级。

```typescript
interface ContextBarProps {
  levels: OverrideLevel[];
  activeLevel: OverrideLevel;
  /** 各层级覆盖计数 */
  overrideCounts: Record<OverrideLevel, number>;
  onLevelChange: (level: OverrideLevel) => void;
}
```

**视觉规格**:

```
┌─────────────────────────────────────────────┐
│  [ T ]     [ G ]     [ I ]     [ M ]        │   ContextBar (32px)
│  Templ.    Group     Image     Manual        │
│  ·3 ovr    ·1 ovr    ·0 ovr     ←active      │
└─────────────────────────────────────────────┘
```

- 高度: 32px
- 4 个等宽按钮, 激活按钮底部 2px accent 线条
- 按钮下方小字显示该层级覆盖计数
- 有覆盖的按钮右侧显示小 OverrideDot

---

## ParamRow 三种编辑模式

每个 ParamRow 根据当前层级的覆盖状态呈现不同交互模式:

```mermaid
stateDiagram-v2
    [*] --> inherited: 初始状态
    inherited --> overridden: 用户编辑值
    inherited --> expression: 点击编写表达式
    overridden --> inherited: 重置为继承
    overridden --> expression: 切换到表达式
    expression --> overridden: 转换为静态值
    expression --> inherited: 清除表达式
```

### 模式对比

| 模式 | OverrideDot | Widget 状态 | 值来源 | 编辑操作 |
|------|-------------|-------------|--------|---------|
| **Inherited** | ⬜ 灰色空心 | 显示值但只读/灰色 | 上层级的最终值 | 点击 OverrideDot → 在当前层级创建覆盖 |
| **Overridden** | 🟡 黄色实心 | 完全可编辑 | 当前层级设定的值 | 直接编辑 → 自动更新覆盖 |
| **Expression** | 🔵 蓝色实心带 f(x) | 显示输入框替代 Widget | 表达式计算结果 | 编辑表达式 → 动态计算 |

```typescript
type ParamEditMode = 'inherited' | 'overridden' | 'expression';

interface ParamRowOverrideState {
  mode: ParamEditMode;
  value?: unknown;                     // 当前层级设定的值
  expression?: string;                 // 表达式字符串
  inheritedFrom: OverrideLevel | null; // 继承来源层级
  effectiveValue: unknown;             // 最终有效值
}
```

---

## 覆盖菜单

点击 OverrideDot 弹出覆盖菜单, 提供覆盖操作选项:

```
┌───────────────────┐
│ ⬜ Inherited from  │  ← 来源说明 (只读)
│    Image level     │
│───────────────────│
│ 🖊  Set Value Here  │  ← 在当前层级设定值
│ 🔄 Reset to Inherited│  ← 清除当前层级的覆盖
│ fx  Edit Expression │  ← 打开表达式编辑器
│───────────────────│
│ 继承链:            │
│    Template:  0.00 │  ← 各层级的值 (只读)
│    Group:     0.50 │
│    Image:     --   │
│    Manual:    --   │  ← 当前层级高亮
└───────────────────┘
```

```typescript
interface OverrideMenuProps {
  currentState: ParamRowOverrideState;
  onSetValue: () => void;              // 在当前层级设置固定值
  onResetToInherited: () => void;      // 重置为继承
  onEditExpression: () => void;        // 编写表达式
  inheritedValues: Record<OverrideLevel, unknown>;  // 各层级值
}
```

---

## 继承链计算

### 算法

```typescript
// stores/useOverrideStore.ts — 核心继承链计算

const LEVEL_PRIORITY: OverrideLevel[] = ['manual', 'image', 'group', 'template'];

getEffectiveValue: (nodeId: string, paramKey: string) => {
  const key = `${nodeId}:${paramKey}`;
  const overrides = get().overrides;
  
  // 按优先级从高到低遍历层级
  for (const level of LEVEL_PRIORITY) {
    const entry = overrides[`${key}:${level}`];
    if (entry) {
      if (entry.expression) {
        return evaluateExpression(entry.expression, entry.value);
      }
      return entry.value;
    }
  }
  
  // 无覆盖: 返回后端定义的 template 默认值
  const node = usePipelineStore.getState().nodes.find(n => n.id === nodeId);
  return node?.data.schema_json?.properties?.[paramKey]?.default ?? null;
},

getOverrideState: (nodeId: string, paramKey: string) => {
  const key = `${nodeId}:${paramKey}`;
  const overrides = get().overrides;
  const activeLevel = get().activeLevel;
  
  // 检查当前层级是否有覆盖
  const activeEntry = overrides[`${key}:${activeLevel}`];
  
  if (activeEntry?.expression) {
    return {
      mode: 'expression',
      effectiveValue: evaluateExpression(activeEntry.expression, activeEntry.value),
      inheritedFrom: activeLevel,
    };
  }
  
  if (activeEntry) {
    return {
      mode: 'overridden',
      effectiveValue: activeEntry.value,
      inheritedFrom: activeLevel,
    };
  }
  
  // 继承模式: 查找向上最近的有值层级
  const startIndex = LEVEL_PRIORITY.indexOf(activeLevel);
  for (let i = startIndex + 1; i < LEVEL_PRIORITY.length; i++) {
    const upperEntry = overrides[`${key}:${LEVEL_PRIORITY[i]}`];
    if (upperEntry) {
      return {
        mode: 'inherited',
        effectiveValue: upperEntry.expression 
          ? evaluateExpression(upperEntry.expression, upperEntry.value)
          : upperEntry.value,
        inheritedFrom: LEVEL_PRIORITY[i],
      };
    }
  }
  
  // 全无覆盖: 使用默认值
  return {
    mode: 'inherited',
    effectiveValue: null,
    inheritedFrom: null,
  };
}
```

### 计算示例

假设 `exposure.ev` 参数在各层级的覆盖状态:

```
Template (level 0):  ev = 0.0    ← 默认值
Group    (level 1):  ev = 0.5    ← 分组覆盖 (所有风景照 +0.5EV)
Image    (level 2):  --          ← 无覆盖 (继承组值)
Manual   (level 3):  ev = 1.0    ← 手动覆盖 (当前编辑再提亮)

最终有效值: ev = 1.0 (取自 Manual 层级)
```

若清除 Manual 的覆盖:

```
Manual   (level 3):  --          ← 已清除
最终有效值: ev = 0.5 (继承自 Group 层级)
```

---

## 表达式覆盖

表达式覆盖允许用户输入 JavaScript 表达式动态计算参数值。

### 语法规则

| 表达式 | 含义 | 示例结果 |
|--------|------|---------|
| `$prev * 2` | 继承值的 2 倍 | 若继承值 0.5, 结果为 1.0 |
| `$prev + 0.3` | 继承值加偏移 | 若继承值 0.5, 结果为 0.8 |
| `clamp($prev, 0, 1)` | 限制在 [0,1] 范围 | 若继承值 1.5, 结果为 1.0 |
| `$groups.cat` | 引用分类元数据 | 动态值 |

### 表达式编辑器

```typescript
interface ExpressionEditorProps {
  /** 当前表达式字符串 */
  value: string;
  /** 预览值 (表达式计算结果) */
  previewValue?: unknown;
  /** 继承值 ($prev) */
  inheritedValue?: unknown;
  /** 表达式变化回调 */
  onChange: (expr: string) => void;
  /** 确认提交 */
  onSubmit: () => void;
  /** 取消 (恢复之前) */
  onCancel: () => void;
}
```

**视觉规格**:

```
┌─────────────────────────────────────┐
│ fx  $prev * 1.5                     │  ← 等宽字体输入框
│─────────────────────────────────────│
│ Preview: 0.75                       │  ← 实时计算结果
│─────────────────────────────────────│
│ Variables:                          │
│   $prev   — 继承值 (0.50)           │  ← 可用变量提示
│   $meta   — 图像元数据               │
│─────────────────────────────────────│
│ [Cancel]  [Apply]                   │
└─────────────────────────────────────┘
```

### 表达式执行

```typescript
// 使用 Function 构造器 (在受控环境中)
function evaluateExpression(expr: string, prevValue: unknown): unknown {
  try {
    const fn = new Function('$prev', `"use strict"; return (${expr});`);
    return fn(prevValue);
  } catch {
    return `Error: ${expr}`;
  }
}
```

> **安全性**: 表达式在 WebView 沙箱中执行, Tauri 权限已限制文件系统访问, 无安全风险。

---

## 多选覆盖处理

当 Filmstrip 中多选图像后编辑参数时, 覆盖系统需处理多选的一致性。

### 覆盖一致性状态

| 一致性状态 | UI 表现 | 行为 |
|-----------|---------|------|
| `same` | 正常显示值 | 编辑同步到所有选中图像 |
| `mixed` | 显示 `--` 占位符 | 编辑时设定新值到所有图像 |
| `partially_overridden` | OverrideDot 半覆盖 (半黄半灰) | 编辑覆盖所有图像 |

```typescript
interface MultiSelectOverrideState {
  multiSelect: boolean;
  consistency: 'same' | 'mixed' | 'partially_overridden';
  onBatchSet: (value: unknown) => void;
  onBatchReset: () => void;
}
```

### 批量编辑流程

```mermaid
sequenceDiagram
    participant User as 用户
    participant Panel as ParameterPanel
    participant OvrStore as useOverrideStore
    participant FlmStore as useFilmstripStore
    
    User->>Panel: 在多选模式下编辑曝光值
    
    Panel->>Panel: 检测 multiSelect=true
    
    alt all images have same value
        Panel->>OvrStore: setOverrideForAll(nodeIds, key, value)
        OvrStore->>OvrStore: 遍历所有选中图像的节点
        OvrStore->>OvrStore: 为每张图的节点设置覆盖
    else mixed values
        Panel->>Panel: 显示 "--" 占位符
        User->>Panel: 编辑新值
        Panel->>OvrStore: setOverrideForAll(nodeIds, key, value)
        OvrStore->>FlmStore: getState().selectedIds → 所有节点
        OvrStore->>OvrStore: 统一设置值
    end
    
    OvrStore->>Backend: invoke('pipeline.set_params', ...)
```

---

## 覆盖系统的键盘交互

| 快捷键 | 操作 |
|--------|------|
| Alt+1/2/3/4 | 切换到 T/G/I/M 层级 |
| Alt+Click OverrideDot | 直接在当前层级创建覆盖 |
| Ctrl+Alt+R | 重置当前参数覆盖 |
| Shift+Click OverrideDot | 打开覆盖菜单 |

---

## 覆盖数据持久化

覆盖数据与管线预设一同持久化:

```typescript
// 预设中包含覆盖信息
interface Preset {
  id: string;
  name: string;
  nodes: PipelineNode[];
  edges: PipelineEdge[];
  overrides: Record<string, OverrideEntry>;  // 覆盖数据
  createdAt: number;
  updatedAt: number;
}
```

| 存储位置 | 内容 | 生命周期 |
|---------|------|---------|
| 运行时 (Zustand) | 当前会话的所有覆盖 | 内存, 刷新丢失 |
| Preset JSON (文件) | 预设配套的覆盖 | 用户保存/加载 |
| 后端持久化 (Rust) | 每张图像的覆盖记录 | 跨会话持久 |

---

## 覆盖系统使用场景示例

### 场景一: 批量统一 + 单图微调

摄影师拍摄了 100 张风景照, 需要统一增加曝光 +0.5EV, 但其中一张逆光照片需要额外 +1.0EV:

```
操作流程:
1. Template 层级: 定义预设, exposure.ev = 0.0 (默认)
2. Group 层级: 选中所有风景照 → 设置 ev = +0.5 (组覆盖)
3. Image 层级: 选中逆光照片 → 设置 ev = +1.0 (单图覆盖)
4. Manual 层级: 当前编辑逆光照片时手动调整到 ev = +1.5 (手动覆盖)

继承链计算:
  Template: 0.0 (跳过, 被覆盖)
  Group:    +0.5 (跳过, 被覆盖)
  Image:    +1.0 (跳过, 被覆盖)
  Manual:   +1.5 (最终值)
```

### 场景二: 预设应用与个性化调整

用户从社区下载了一个"胶片模拟"预设 (Template 层级), 在此基础上进行个性化调整:

```
加载预设后:
- 预设定义了 tone_curve, contrast, white_balance 等参数
- 用户在 Group 层级调整了 white_balance (群组色温修正)
- 用户在 Manual 层级微调了 tone_curve (手动曲线调整)

效果: 
- tone_curve: Manual 值覆盖预设值
- white_balance: Group 值覆盖预设值
- contrast: 继承 Template (预设原始值)
```

### 场景三: 表达式动态值

用户在 Group 层级设置了一个表达式, 使所有照片的饱和度根据镜头焦距动态变化:

```
Group 层级: saturation = "$meta.focal_length > 200 ? 0.8 : 1.2"

结果: 长焦照片 (焦距 > 200mm) 饱和度 0.8, 广角照片饱和度 1.2
```

## 覆盖系统实现细节

### 覆盖数据存储结构

```typescript
// 覆盖系统的数据模型
interface OverrideStore {
  // 覆盖条目: key = "nodeId:paramKey:level"
  overrides: Map<string, OverrideEntry>;
  
  // 当前激活的编辑层级
  activeLevel: OverrideLevel;
}

interface OverrideEntry {
  value: unknown;           // 覆盖值
  expression?: string;      // 可选表达式
  createdAt: number;        // 时间戳
  updatedAt: number;        // 最后修改时间
}
```

### 覆盖与后端同步

前端覆盖数据本质上是对后端 DAG 节点参数的本地覆写:

```
前端覆盖系统 (本地)        后端 DAG 管线 (服务端)
─────────────────────    ─────────────────────
OverrideStore 保存       image.exposure 节点
当前层级的覆盖值            参数: { ev: 0.5 }
│                          │
│  编辑参数时:               │
│  setOverride() ──────→  invoke('pipeline.set_params')
│  同时更新 Store           更新后端节点参数
│                          │
│  切换图像时:               │
│  loadGraph() ←────────  invoke('pipeline.status')
│  重置覆盖数据              加载新图像的覆盖
```

### 多层级编辑的 UI 反馈

当用户在不同层级编辑时, 参数面板提供明确的视觉反馈:

| 用户操作 | 界面反馈 |
|---------|---------|
| 切换到 Manual 层级 | ContextBar 中 M 按钮高亮, ParamRow 中编辑模式变为可编辑 |
| 在 Group 层级编辑 | OverrideDot 变为黄色, 提示"Group level override active" |
| 查看继承来源 | 悬停 OverrideDot 显示"Value inherited from Image level: +1.0" |
| 清除覆盖值 | OverrideDot 切换回灰色空心, Widget 恢复为只读显示 |

### 覆盖系统的键盘工作流

| 快捷键 | 操作 |
|--------|------|
| Alt+1 | 切换到 Template 层级 (只读查看) |
| Alt+2 | 切换到 Group 层级 |
| Alt+3 | 切换到 Image 层级 |
| Alt+4 | 切换到 Manual 层级 (默认编辑层级) |
| Alt+Click 参数 | 在当前层级为该参数创建覆盖 |
| Ctrl+Alt+R | 清除当前参数的覆盖 (恢复继承) |
| F2 | 打开表达式编辑器 (仅在覆盖模式) |

---

## 覆盖冲突检测

当多个覆盖源冲突时, 系统进行检测和提示:

| 冲突类型 | 检测条件 | UI 提示 |
|---------|---------|--------|
| 层级冲突 | 同一参数在多个层级有值 | OverrideDot 显示"继承链"菜单说明各层级值 |
| 预设冲突 | 加载预设时覆盖值与应用覆盖相悖 | 对话框: "Preset override conflicts with existing overrides" |
| 表达式错误 | 表达式语法错误或运行时异常 | ExpressionEditor 底栏红色错误提示 |
| 批量不一致 | 多选图像同一参数值不同 | ParamRow 显示 "--" 占位符 |
