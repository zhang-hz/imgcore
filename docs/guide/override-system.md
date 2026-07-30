# 四级覆盖系统

四级覆盖系统（Override System）是 imgcore 最具特色的高级功能。它允许你在不同层级上定义参数值，并通过优先级解析获得最终生效的值。这一设计借鉴了 Lightroom 的覆盖机制，但在实现上更加灵活和透明。

---

## 为什么需要覆盖系统

### 场景分析

想象一下这个典型的修图场景：

> 你为一场婚礼拍摄了 500 张照片。所有照片应该使用同一套基础调色方案（预设模板），但其中 50 张室内照片需要额外 +0.5EV 曝光补偿，而新娘的个人特写需要独立的肤色调整。

如果使用传统方式，你需要：
- 方案 A：创建 3 个不同的预设，分别处理不同批次（麻烦）
- 方案 B：处理完所有照片后，一张一张手动微调（耗时）
- 方案 C：使用 Lightroom 的覆盖/同步功能（需要来回切换）

### 覆盖系统的解决方案

四级覆盖系统为这个问题提供了优雅的解决方案：

| 层级 | 作用范围 | 示例 |
|------|---------|------|
| **Template（模板）** | 所有使用该预设的照片 | 基础调色方案（对比度 + 清晰度） |
| **Group（分组）** | 某一组照片 | 室内照片额外 +0.5EV |
| **Image（单张）** | 单张特定照片 | 新娘特写的肤色微调 |
| **Manual（手动）** | 当前编辑会话 | 临时试调的效果 |

你只需在相应的层级上设置不同的参数值，系统会自动按照优先级解析出每张照片的最终参数。

---

## 架构原理

### 层级定义

覆盖系统定义了 4 个层级，从上到下优先级递增：

```mermaid
flowchart TB
    subgraph OverrideLayers["四级覆盖层级 - 优先级从上到下递增"]
        direction TB
        L4[Level 4: Manual - 手动编辑<br/>最高优先级<br/>当前编辑会话中的手动调整]
        L3[Level 3: Image - 单张图像<br/>对某张特定照片的独立调整]
        L2[Level 2: Group - 分组<br/>对某个分组的批量调整]
        L1[Level 1: Template - 模板<br/>最低优先级<br/>预设定义的基准参数]
    end

    L4 -->|继承/覆盖| L3
    L3 -->|继承/覆盖| L2
    L2 -->|继承/覆盖| L1
```

### 优先级解析规则

1. **从高到低查找**：对于某个参数，系统从 Manual 层级开始向下查找
2. **使用第一个找到的值**：如果 Manual 层级有显式设置，直接使用该值
3. **继承**：如果高层级没有设置，则使用下一层级的设置值
4. **递归**：一直递归到 Template 层级（总是有值，除非参数没有默认值）

**解析流程**：

```mermaid
flowchart TD
    A[查询参数 P 的最终值] --> B{Manual 层级<br/>显式设置了 P?}
    B -->|是| C[返回 Manual 值]
    B -->|否| D{Image 层级<br/>显式设置了 P?}
    D -->|是| E[返回 Image 值]
    D -->|否| F{Group 层级<br/>显式设置了 P?}
    F -->|是| G[返回 Group 值]
    F -->|否| H{Template 层级<br/>显式设置了 P?}
    H -->|是| I[返回 Template 值]
    H -->|否| J[返回参数默认值]
    C --> K[最终有效值]
    E --> K
    G --> K
    I --> K
    J --> K
```

### 覆盖状态

每个参数在每个层级上有三种覆盖状态：

| 状态 | OverrideDot 显示 | 说明 |
|------|-----------------|------|
| **Inherited（继承）** | ⬜ 灰色空心圆 | 未在当前层级设置，值来自上层（或默认值） |
| **Overridden（覆盖）** | 🟡 黄色实心圆 | 在当前层级显式设置了值 |
| **Expression（表达式）** | 🔵 蓝色实心圆 + "f(x)" | 使用表达式动态计算值 |

---

## ContextBar — 覆盖层级上下文栏

ContextBar 位于 ParameterPanel 的顶部（PluginHeader 上方），是管理覆盖层级的主要入口。

```
┌─────────────────────────────────────────┐
│  [ T ]   [ G ]   [ I ]   [ M ]         │  ← 四个层级按钮
│  Template Group   Image   Manual        │
│                                         │
│  ── 当前选中层级 (底部蓝色指示条)        │
└─────────────────────────────────────────┘
```

### 层级按钮

| 按钮 | 标签 | 说明 |
|------|------|------|
| T | Template | 预设模板层级 |
| G | Group | 当前分组层级 |
| I | Image | 单张图像层级 |
| M | Manual | 手动编辑层级 |

**视觉反馈**：
- 激活的层级按钮底部显示 2px 蓝色指示条
- 如果该层级有任何覆盖值，按钮上显示覆盖计数 Badge
- 悬停时显示该层级的覆盖统计信息

### 切换层级

点击对应的层级按钮，当前编辑层级切换到该层。切换后：

- ParameterPanel 中的所有参数行显示该层级的覆盖状态
- Widget 中的值显示该层级的设定值（如果该层未覆盖则为继承值，显示为只读状态）
- 新的参数编辑将写入当前选中的层级

---

## ParamRow — 参数行的三种编辑模式

每个参数行（ParamRow）根据当前覆盖状态呈现不同的编辑模式。

### Inherited（继承模式）

```
Param Name: [================●=========] 0.00  ⬜
```

- **OverrideDot**：灰色空心圆（⬜）
- **Widget**：显示继承值，但处于只读状态（灰色文字，不可编辑）
- **值来源**：来自上层级的有效值
- **操作**：点击 OverrideDot 或在 Widget 上交互 → 自动在当前层级创建覆盖

### Overridden（覆盖模式）

```
Param Name: [================●=========] 1.50  🟡
```

- **OverrideDot**：黄色实心圆（🟡）
- **Widget**：完全可编辑状态
- **值来源**：当前层级设定的值
- **操作**：编辑 Widget 更新值；点击 OverrideDot 打开覆盖菜单

### Expression（表达式模式）

```
Param Name: [ $baseValue * 1.5          ]  🔵 f(x)
```

- **OverrideDot**：蓝色实心圆 + "f(x)"（🔵）
- **Widget**：被表达式输入框取代
- **值来源**：JavaScript 表达式计算结果
- **操作**：编辑表达式；点击 OverrideDot 打开覆盖菜单

### 覆盖菜单

点击 OverrideDot 弹出覆盖菜单，提供以下选项：

```
───────────────
当前状态: Overridden at Image level
───────────────
✏️ Edit Value          编辑参数值
🔄 Reset to Inherited  重置为继承值
📝 Edit Expression...  编辑表达式...
───────────────
继承链:
  Template:    0.00
  Group:       (not set)
  Image:       1.50  ← current
  Manual:      (not set)
───────────────
Effective: 1.50
───────────────
```

菜单底部显示完整的继承链，让用户一目了然地看到每个层级的设置情况和最终的有效值。

---

## 覆盖系统的使用场景

### 场景一：分组级别的批量微调

**需求**：室内照片需要额外 +0.5EV 曝光补偿。

**操作步骤**：
1. 在 Filmstrip 中将室内照片归为一个分组 "Indoor"
2. 在 Develop 视图中选中该分组（单击分组树中的 "Indoor"）
3. 在 ContextBar 中切换到 **Group** 层级
4. 找到 Exposure 节点的 EV 参数
5. 此时 EV 参数处于 Inherited 状态（显示模板值）
6. 点击 OverrideDot 或直接拖拽滑块 → 自动创建 Group 覆盖
7. 将 EV 调整为 +0.5
8. 验证：切换到其他分组的照片，EV 值恢复为模板值

```mermaid
flowchart LR
    subgraph GroupOverride["分组覆盖示例"]
        A[Template 层级<br/>EV: 0.0<br/>对比度: +20] --> B[Group "Indoor"<br/>EV: +0.5 ← 覆盖<br/>对比度: 继承]
        B --> C[Group "Outdoor"<br/>EV: 继承 (-0.3)<br/>对比度: 继承]
    end
```

### 场景二：单张照片的独立调整

**需求**：某张特定照片需要独立的肤色调整。

**操作步骤**：
1. 在 Filmstrip 中选中该照片
2. 在 ContextBar 中切换到 **Image** 层级
3. 找到需要调整的参数（如 Tone Curve 或 Saturation）
4. 参数初始状态为 Inherited（继承 Group 或 Template 的值）
5. 编辑参数 → 自动在 Image 层级创建覆盖
6. 黄色 OverrideDot 指示该参数现在由 Image 层级覆盖

**单张覆盖的隔离性**：
- Image 层级的覆盖仅影响当前选中的单张照片
- 同一分组中的其他照片不受影响
- 如果你在 Filmstrip 中选中了多张照片，编辑参数时会有特殊处理（见下文"多选覆盖"）

### 场景三：模板级别的全局调整

**需求**：希望所有使用当前预设的照片整体降低饱和度。

**操作步骤**：
1. 在 ContextBar 中切换到 **Template** 层级
2. 找到 Saturation 参数
3. 编辑参数 → 创建 Template 覆盖
4. 所有继承该模板的照片的饱和度都会变化

> 注意：Template 层级是优先级最低的层级。如果某个参数在 Group、Image 或 Manual 层级有覆盖，Template 级别的调整不会影响该照片。

### 场景四：使用表达式动态计算

**需求**：某些照片需要根据原始曝光度动态调整。

**操作步骤**：
1. 在 Image 层级下点击 OverrideDot → "Edit Expression"
2. 输入表达式，如 `$baseExposure * 1.2`
3. 确认后，参数值变为表达式计算结果
4. OverrideDot 变为蓝色 "f(x)" 状态

**支持的表达式**：
- 基本算术运算：`+`, `-`, `*`, `/`
- 变量引用：`$baseExposure`、`$iso` 等
- 条件表达式：`$ev > 0 ? $ev * 1.1 : $ev`
- 数学函数：`min()`, `max()`, `clamp()`

---

## 多选覆盖处理

当在 Filmstrip 中选中多张照片时，覆盖系统的行为会相应调整。

### 一致性检测

| 情况 | ParameterPanel 显示 | OverrideDot |
|------|-------------------|-------------|
| 所有选中照片该参数值相同 | 正常显示值 | 正常显示 |
| 值不同 | 显示 "--" 占位符 | 半覆盖状态（半黄半灰） |
| 部分有覆盖 | 显示 "--" | 半覆盖状态 |

### 批量操作

多选模式下，编辑参数时的行为：

| 操作 | 效果 |
|------|------|
| 编辑参数值 | 将新值应用到所有选中照片的当前层级 |
| 点击 OverrideDot → Reset | 清除所有选中照片的该参数覆盖 |
| 切换覆盖层级 | 切换到指定层级，显示该层级的状态 |

---

## OverrideDot 组件详解

OverrideDot 是覆盖系统的可视化指示器，位于每个参数行标签的右侧。

### 视觉规格

```
⬜  Inherited  - 灰色空心圆 (8x8px)
    颜色: #888888
    含义: 值继承自上层级，未在当前层级设置

🟡  Overridden - 黄色实心圆 (12x12px)
    颜色: #f1c40f
    含义: 在当前层级显式设置值

🔵  Expression - 蓝色实心圆带 "f(x)" (12x12px)
    颜色: #3498db
    含义: 使用表达式动态计算值
```

### 交互行为

| 操作 | 行为 |
|------|------|
| 悬停 | 显示 tooltip："Inherited from Group: +0.5" 或 "Overridden at Image: 1.5" |
| 单击（Inherited 状态） | 在当前层级创建覆盖，Widget 变为可编辑 |
| 单击（Overridden 状态） | 打开覆盖菜单 |
| 单击（Expression 状态） | 打开表达式编辑器 |

---

## 覆盖数据模型

### 数据结构

覆盖数据在 `useOverrideStore` 中管理，核心数据结构如下：

```typescript
interface OverrideState {
  activeLevel: OverrideLevel;           // 当前编辑层级
  
  // 覆盖数据存储
  overrides: Record<string, {
    level: OverrideLevel;               // 所属层级
    value: unknown;                     // 覆盖值
    expression?: string;                // 可选表达式
  }>;
  
  // 操作方法
  setActiveLevel: (level: OverrideLevel) => void;
  setOverride: (nodeId: string, paramKey: string, value: unknown) => void;
  setExpression: (nodeId: string, paramKey: string, expr: string) => void;
  clearOverride: (nodeId: string, paramKey: string) => void;
  clearAllOverrides: (level?: OverrideLevel) => void;
  
  // 查询方法
  getEffectiveValue: (nodeId: string, paramKey: string) => unknown;
  getOverrideState: (nodeId: string, paramKey: string) => ParamOverrideState;
}
```

### 继承链计算

`getEffectiveValue` 方法的执行逻辑：

```mermaid
flowchart TD
    A[getEffectiveValue] --> B[按层级优先级排序]
    B --> C[从 Manual 开始]
    C --> D{Manual 有覆盖?}
    D -->|是| E[返回 Manual.value]
    D -->|否| F{Image 有覆盖?}
    F -->|是| G[返回 Image.value]
    F -->|否| H{Group 有覆盖?}
    H -->|是| I[返回 Group.value]
    H -->|否| J{Template 有覆盖?}
    J -->|是| K[返回 Template.value]
    J -->|否| L[返回 Schema.default]
```

---

## 覆盖系统的视觉反馈

### ParameterPanel 中的覆盖展示

```
┌─────────────────────────────────────────┐
│  [T] [G] [I] [M]        ← ContextBar   │
│                         当前层级: Image  │
├─────────────────────────────────────────┤
│  ☀️ Exposure                            │
│  ─────────────────────────────────────  │
│  EV: [=========●========] 1.00  🟡     │  ← Overridden at Image
│  Contrast: [====●=======] 0.00  ⬜      │  ← Inherited from Template
│  Saturation: [====●=====] 1.00  ⬜     │  ← Inherited from Group
│                                         │
│  🎨 Tone Curve                          │
│  ─────────────────────────────────────  │
│  RGB Curve: [ f(x) chart ]       🔵    │  ← Expression
└─────────────────────────────────────────┘
```

### Filmstrip 缩略图的覆盖提示

在 Filmstrip 中，有覆盖的照片会在缩略图左下角显示 OverrideDot：

```
┌─────────┐
│         │
│   📷    │
│  🟡     │              ← 左下角 OverrideDot (黄色 = 有覆盖)
│         │
└─────────┘
```

- 无覆盖：不显示 OverrideDot
- 有 Image 层级覆盖：显示黄色 OverrideDot
- 有表达式覆盖：显示蓝色 OverrideDot

这使得用户在浏览缩略图时可以快速识别哪些照片有独立的覆盖设置。

---

## 最佳实践

### 推荐的层级使用策略

| 层级 | 适用场景 | 建议 |
|------|---------|------|
| **Template** | 基础调色方案 | 设置所有照片共用的参数（对比度、清晰度、镜头校正） |
| **Group** | 按拍摄条件分组 | 按光线条件、场景类型分组微调（室内/室外、白天/夜晚） |
| **Image** | 单张特殊照片 | 个别需要特殊处理的照片（肖像肤色、特殊效果） |
| **Manual** | 当前编辑测试 | 临时试调，不满意可随时重置 |

### 避免覆盖冲突

1. **保持 Template 简洁**：不要在 Template 中设置过多复杂参数，保留给低层级微调空间
2. **明确层级边界**：如果某参数需要在多张照片中不同，优先在 Group 层级处理而非逐张 Image 覆盖
3. **善用继承链检查**：遇到意外效果时，检查覆盖菜单中的继承链，确认值来自哪里
4. **避免层级深度嵌套**：不推荐在 Image 层级再覆盖 Group 层级已覆盖的值（虽然技术上支持）

### 性能考虑

覆盖系统的性能影响很小：
- 覆盖数据存储在内存中的 `useOverrideStore`
- 继承链计算是 O(n)，n = 4（固定的层级数）
- 参数编辑时触发的 DAG 重算与覆盖系统无关

---

## 故障排除

### 修改参数但效果不变

**原因**：可能在错误的层级编辑参数。例如，你在 Group 层级修改了 EV，但该参数在 Image 层级有覆盖，导致 Group 的修改不生效。

**解决**：
1. 打开覆盖菜单查看继承链
2. 确认哪个层级的值实际生效
3. 在正确的层级修改，或清除高优先级的覆盖

### 不小心创建了多余的覆盖

**操作**：点击覆盖菜单 → "Reset to Inherited" → 清除当前层级的覆盖

### 表达式不生效

**原因**：表达式语法错误或引用了不存在的变量。

**解决**：检查表达式输入框是否有红色错误提示。常见问题包括：
- 变量名拼写错误
- 缺少操作符
- 除零错误

### 多选时显示 "--" 占位符

**含义**：选中的多张照片在该参数上值不一致。

**操作**：直接编辑参数会将新值应用到所有选中的照片。

---

## 快捷键速查

| 快捷键 | 功能 |
|--------|------|
| `Ctrl+Shift+T` | 切换到 Template 层级 |
| `Ctrl+Shift+G` | 切换到 Group 层级 |
| `Ctrl+Shift+I` | 切换到 Image 层级 |
| `Ctrl+Shift+M` | 切换到 Manual 层级 |
| `Ctrl+Shift+R` | 清除当前参数的覆盖 |

---

## 本章小结

通过本章的学习，你应该掌握了：

1. **覆盖系统原理**：四级层级、优先级解析、继承链
2. **ContextBar**：层级切换、覆盖状态展示
3. **三种编辑模式**：Inherited（继承）、Overridden（覆盖）、Expression（表达式）
4. **OverrideDot**：三种状态的可视化指示器
5. **使用场景**：模板级别调整、分组批量微调、单张独立调整、动态表达式
6. **多选覆盖**：一致性检测、批量操作
7. **最佳实践**：层级使用策略、避免冲突

四级覆盖系统是 imgcore 与同类软件相比的核心差异化功能。掌握它后，你将能够以极高的效率处理大批量照片的批量调整与差异化微调。下一章，我们将学习[设置与快捷键](./settings)，优化你的工作环境。
