# 控件体系

本文档定义 imgcore 前端的 Widget 控件架构: 14 种 WidgetKind 到 React 组件的映射、Schema 驱动渲染流程以及 CurveWidget 等复杂控件的完整实现。

## Widget 架构总览

```mermaid
graph TB
    subgraph "后端"
        A["JSON Schema draft-07<br/>properties → {type, widget, min, max, enum...}"]
    end
    
    subgraph "前端 WidgetRegistry"
        B["schemaToParamRows()<br/>遍历 properties"]
        C["WidgetKind 推断<br/>widget 字段 / type 降级"]
        D["WIDGET_MAP<br/>WidgetKind → Component"]
    end
    
    subgraph "控件层"
        E["SliderWidget<br/>有界数值"]
        F["NumberWidget<br/>精确数值"]
        G["EnumWidget<br/>枚举选择"]
        H["BoolWidget<br/>布尔开关"]
        I["ColorPicker<br/>色彩拾取"]
        J["CurveWidget<br/>色调曲线"]
        K["FilePathInput<br/>文件路径"]
        L["CoordinateInput<br/>坐标/尺寸"]
        M["MaskHlsWidget<br/>HSL 蒙版"]
        N["LensfunWidget<br/>镜头校正"]
        O["RectangleWidget<br/>矩形选区"]
        P["BrushWidget<br/>笔刷"]
        Q["TextWidget<br/>文本输入"]
    end
    
    subgraph "渲染层"
        R["ParamRow<br/>标签 + OverrideDot + Widget"]
        S["ParamSection<br/>分组 + 折叠"]
        T["ControlPanel<br/>可滚动容器"]
    end
    
    A --> B
    B --> C
    C --> D
    D --> E
    D --> F
    D --> G
    D --> H
    D --> I
    D --> J
    D --> K
    D --> L
    D --> M
    D --> N
    D --> O
    D --> P
    D --> Q
    
    E --> R
    F --> R
    G --> R
    H --> R
    I --> R
    J --> R
    K --> R
    L --> R
    M --> R
    N --> R
    O --> R
    P --> R
    Q --> R
    R --> S
    S --> T
```

## 控件映射表

| # | WidgetKind | 组件 | Schema 触发条件 | 适用算子 |
|---|-----------|------|----------------|---------|
| 1 | `slider` | SliderWidget | `type: "number"` + `minimum` + `maximum` | exposure.ev, levels.gamma, white_balance.temperature |
| 2 | `number` | NumberWidget | `type: "number"`/`"integer"` 无范围 | crop.x, crop.y, crop.width, crop.height |
| 3 | `enum` | EnumWidget | `type: "string"` + `enum` 数组 | output.format, color_space.from, color_space.to |
| 4 | `bool` | BoolWidget | `type: "boolean"` | crop.flip_h, crop.flip_v |
| 5 | `color` | ColorPicker | `widget: "color"` | (扩展色彩参数) |
| 6 | `point` | CoordinateInput | `widget: "point"` 或 `type: "array"` length 2 | (坐标参数) |
| 7 | `size` | CoordinateInput | `widget: "size"` | (宽高参数) |
| 8 | `path` | FilePathInput | `widget: "path"` | input.source, output.destination |
| 9 | `curve` | CurveWidget | `widget: "curve"` 或 `type: "array"` + tone curve | tone_curve.curve_r, curve_g, curve_b |
| 10 | `mask_hls` | MaskHlsWidget | `widget: "mask_hls"` | HSL 蒙版参数 |
| 11 | `lensfun` | LensfunWidget | `widget: "lensfun"` | 镜头校正参数 |
| 12 | `rectangle` | RectangleWidget | `widget: "rectangle"` | 矩形裁剪参数 |
| 13 | `brush` | BrushWidget | `widget: "brush"` | 笔刷参数 |

> 14 个变体中的第 14 个 `Custom` 不占用独立枚举值, 由插件自定义 schema 通过 `widget: "custom"` 触发, 映射到 `CustomWidget` 动态渲染。

---

## WidgetRegistry 实现

### 映射表

```typescript
// components/widgets/registry.ts
import { WidgetKind } from '../../types/widgets';

type WidgetComponent = React.ComponentType<WidgetProps>;

const WIDGET_MAP: Record<WidgetKind, WidgetComponent> = {
  [WidgetKind.Slider]:    SliderWidget,
  [WidgetKind.Number]:    NumberWidget,
  [WidgetKind.Enum]:      EnumWidget,
  [WidgetKind.Bool]:      BoolWidget,
  [WidgetKind.Color]:     ColorPicker,
  [WidgetKind.Point]:     CoordinateInput,
  [WidgetKind.Size]:      CoordinateInput,
  [WidgetKind.Path]:      FilePathInput,
  [WidgetKind.Curve]:     CurveWidget,
  [WidgetKind.MaskHls]:   MaskHlsWidget,
  [WidgetKind.Lensfun]:   LensfunWidget,
  [WidgetKind.Rectangle]: RectangleWidget,
  [WidgetKind.Brush]:     BrushWidget,
};

export function getWidget(kind: WidgetKind): WidgetComponent {
  const Component = WIDGET_MAP[kind];
  if (!Component) {
    console.warn(`Unknown WidgetKind: ${kind}, falling back to TextWidget`);
    return TextWidget;
  }
  return Component;
}
```

### 公共 Props 接口

```typescript
// types/widgets.ts
export interface WidgetBaseProps {
  /** 参数键名 (schema 中的 key) */
  paramKey: string;
  /** 参数 Schema 定义 */
  schema: ParameterSchema;
  /** 当前值 */
  value: unknown;
  /** 是否禁用 (继承模式) */
  disabled?: boolean;
  /** 值变化回调 */
  onChange: (value: unknown) => void;
}

export type WidgetProps = 
  | SliderWidgetProps
  | NumberWidgetProps
  | EnumWidgetProps
  | BoolWidgetProps
  | ColorPickerProps
  | CoordinateInputProps
  | FilePathInputProps
  | CurveWidgetProps
  // ... 其他 Props 联合类型
  | WidgetBaseProps;
```

---

## Schema 驱动渲染流程

```mermaid
sequenceDiagram
    participant Store as usePipelineStore
    participant ControlPanel as ControlPanel
    participant SchemaUtil as schemaToParamRows()
    participant Registry as WidgetRegistry
    participant Widget as Widget 组件

    Store->>ControlPanel: selectedNode.data.schema_json
    ControlPanel->>SchemaUtil: 解析 schema.properties
    SchemaUtil->>SchemaUtil: 遍历每个 param key
    Note over SchemaUtil: 检查 schema.widget 字段<br/>→ 精确匹配 WidgetKind
    
    alt 有 widget 字段
        SchemaUtil->>Registry: getWidget(widget)
    else 无 widget 字段, 推演类型
        SchemaUtil->>SchemaUtil: type + min/max + enum 推断
        SchemaUtil->>Registry: getWidget(inferredKind)
    end
    
    SchemaUtil-->>ControlPanel: ParamRowDef[]
    ControlPanel->>ControlPanel: 按 section 分组
    
    loop 每个 ParamRowDef
        ControlPanel->>Registry: getWidget(kind)
        Registry-->>ControlPanel: WidgetComponent
        ControlPanel->>Widget: 渲染 <Widget ...props />
        Widget-->>ControlPanel: onChange(value)
        ControlPanel->>Store: updateParam(nodeId, key, value)
    end
```

### Schema 解析函数

```typescript
// utils/schema.ts
export interface ParamRowDef {
  key: string;
  schema: ParameterSchema;
  kind: WidgetKind;
  section: string;      // 分组名 (from schema.title or "General")
  order: number;        // 排序优先级
}

export function schemaToParamRows(schema: object): ParamRowDef[] {
  const root = schema as { properties?: Record<string, ParameterSchema> };
  if (!root.properties) return [];
  
  return Object.entries(root.properties)
    .map(([key, prop]) => ({
      key,
      schema: prop,
      kind: inferWidgetKind(prop),
      section: prop.group_title || 'General',
      order: prop.order ?? 999,
    }))
    .sort((a, b) => a.order - b.order);
}

function inferWidgetKind(schema: ParameterSchema): WidgetKind {
  // 1. 精确匹配 widget 字段
  if (schema.widget) return schema.widget as WidgetKind;
  
  // 2. 按 type 降级推断
  switch (schema.type) {
    case 'number':
      return (schema.minimum !== undefined && schema.maximum !== undefined)
        ? WidgetKind.Slider
        : WidgetKind.Number;
    case 'integer':
      return WidgetKind.Number;
    case 'boolean':
      return WidgetKind.Bool;
    case 'string':
      return schema.enum ? WidgetKind.Enum : WidgetKind.Enum; // TextWidget 降级为 Enum 无选项
    case 'array':
      // 判断是否为曲线类型
      if (schema.widget === 'curve') return WidgetKind.Curve;
      return WidgetKind.Enum; // 默认降级
    default:
      return WidgetKind.Number;
  }
}
```

---

## 各 Widget 规格详解

### SliderWidget — 滑块控件

```typescript
interface SliderWidgetProps extends WidgetBaseProps {
  kind: WidgetKind.Slider;
  value: number;
  min: number;
  max: number;
  step?: number;         // 默认 0.01
  defaultValue?: number;
  precision?: number;     // 默认 2
  logarithmic?: boolean;  // 对数刻度 (色温等感知非线性)
  onChange: (value: number) => void;
  onDragStart?: () => void;   // 拖拽开始 → 50ms debounce
  onDragEnd?: () => void;     // 拖拽结束 → 300ms debounce
}
```

**交互模式**:

| 操作 | 行为 |
|------|------|
| 拖拽 thumb | 实时更新值, 连续触发 onChange (50ms debounce) |
| 点击 track | 跳转点击位置 |
| Shift+拖拽 | 精细模式 (step x 0.1) |
| 双击 thumb | 重置为 defaultValue |
| 滚轮 (聚焦时) | 逐 step 增减 |
| 拖拽开始 | 调用 onDragStart → Store 切换快速预览模式 |
| 拖拽结束 | 调用 onDragEnd → Store 切换标准提交模式 |

### NumberWidget — 数值输入

```typescript
interface NumberWidgetProps extends WidgetBaseProps {
  kind: WidgetKind.Number;
  value: number;
  min?: number;
  max?: number;
  step?: number;
  defaultValue?: number;
  isInteger?: boolean;
  unit?: string;        // 后缀, 如 " px"
  onChange: (value: number) => void;
}
```

| 操作 | 行为 |
|------|------|
| 直接输入 | 输入数字, Enter 确认或失焦确认 |
| 上下箭头 | 逐 step 增减 |
| 箭头长按 | 加速增减 (500ms 后 10 倍速) |
| 滚轮 (聚焦) | 逐 step 增减 |
| Esc | 取消编辑, 恢复此前值 |
| 非法输入 | 边框变红, 不提交 |

### EnumWidget — 枚举下拉

```typescript
interface EnumWidgetProps extends WidgetBaseProps {
  kind: WidgetKind.Enum;
  value: string;
  options: string[];
  labels?: Record<string, string>;
  onChange: (value: string) => void;
}
```

| 操作 | 行为 |
|------|------|
| 点击触发器 | 打开下拉面板 |
| 点击选项 | 选中并关闭面板 |
| 输入文字 | 过滤选项列表 |
| 键盘 ↑/↓ | 导航选项 |
| Enter | 确认选中 |
| Esc | 关闭面板 |

### BoolWidget — 布尔开关

```typescript
interface BoolWidgetProps extends WidgetBaseProps {
  kind: WidgetKind.Bool;
  value: boolean;
  label?: string;
  onChange: (value: boolean) => void;
}
```

| 操作 | 行为 |
|------|------|
| 点击 | 切换值 (带动画) |
| 空格 (聚焦时) | 切换值 |

### PathWidget — 文件路径

```typescript
interface FilePathInputProps extends WidgetBaseProps {
  kind: WidgetKind.Path;
  value: string;
  dialogTitle?: string;
  filters?: string[];      // 如 "*.jpg;*.png"
  directory?: boolean;
  onChange: (value: string) => void;
}
```

| 操作 | 行为 |
|------|------|
| 点击文件夹按钮 | 调用 Tauri dialog.open() 文件选择器 |
| 直接输入 | 手动键入路径 |
| 拖放文件 | 从文件管理器拖放 → 自动填充路径 |
| 路径无效 | 文字显示为危险色 |

### ColorPicker — 色彩拾取

```typescript
interface ColorPickerProps extends WidgetBaseProps {
  kind: WidgetKind.Color;
  value: [number, number, number];  // RGB 0..1
  showAlpha?: boolean;
  onChange: (value: [number, number, number]) => void;
}
```

| 操作 | 行为 |
|------|------|
| 点击色块 | 打开拾色器面板 |
| 拖拽色相条 | 选择色相 |
| 拖拽 SV 面 | 选择饱和度+明度 |
| 输入 Hex | 实时更新 |

### CoordinateInput — 坐标/尺寸

```typescript
interface CoordinateInputProps extends WidgetBaseProps {
  kind: WidgetKind.Point | WidgetKind.Size;
  value: [number, number];
  labels: [string, string];   // ["X", "Y"] 或 ["W", "H"]
  min?: [number, number];
  max?: [number, number];
  step?: number;
  onChange: (value: [number, number]) => void;
}
```

两个等宽 NumberWidget 并排, 各带前缀标签。

---

## CurveWidget — 色调曲线控件

CurveWidget 是 imgcore 中最复杂的控件, 支持多点曲线编辑、通道切换和直方图叠加。

### 接口

```typescript
interface CurveWidgetProps extends WidgetBaseProps {
  kind: WidgetKind.Curve;
  /** 控制点数组 [[x0,y0], [x1,y1], ...] */
  value: [number, number][];
  /** 通道标签: "RGB" | "R" | "G" | "B" */
  channel: string;
  /** 曲线颜色 */
  curveColor?: string;
  /** 是否可以添加/删除节点 */
  editable?: boolean;
  onChange: (value: [number, number][]) => void;
}
```

### 组件层级

```mermaid
graph TB
    subgraph "CurveWidget"
        A["CurveWidget<br/>容器组件"]
        B["ChannelTabs<br/>RGB / R / G / B"]
        C["CurveCanvas<br/>180x180px Canvas"]
        D["ControlPoints<br/>控制点可拖拽"]
        E["HistogramOverlay<br/>直方图可选"]
        F["PresetButtons<br/>S 曲线/线性/强对比"]
    end
    
    A --> B
    A --> C
    C --> D
    C --> E
    A --> F
```

### 交互实现

```typescript
// components/widgets/CurveWidget.tsx (核心部分)
function CurveCanvas({ value, channel, curveColor, onChange }: CurveCanvasProps) {
  const canvasRef = useRef<HTMLCanvasElement>(null);
  const [draggingIndex, setDraggingIndex] = useState<number | null>(null);
  
  // 绘制曲线
  useEffect(() => {
    const ctx = canvasRef.current?.getContext('2d');
    if (!ctx) return;
    
    const w = ctx.canvas.width;
    const h = ctx.canvas.height;
    
    // 清空
    ctx.clearRect(0, 0, w, h);
    
    // 绘制网格 (4x4)
    drawGrid(ctx, w, h);
    
    // 绘制对角线 (参考线)
    drawDiagonal(ctx, w, h);
    
    // 绘制曲线 (三次样条插值)
    drawSplineCurve(ctx, value, curveColor || '#ffffff', w, h);
    
    // 绘制控制点
    drawControlPoints(ctx, value, draggingIndex, w, h);
  }, [value, curveColor, draggingIndex]);
  
  // 拖拽控制点
  const handleMouseDown = (e: React.MouseEvent) => {
    const pos = getCanvasPos(e, canvasRef.current!);
    const index = findNearestPoint(pos, value, 8); // 8px 容差
    
    if (index !== -1) {
      setDraggingIndex(index);
    }
  };
  
  // 拖拽中: 限制 X 单调递增, Y 在 [0,1] 范围
  const handleMouseMove = (e: React.MouseEvent) => {
    if (draggingIndex === null) return;
    
    const pos = getCanvasPos(e, canvasRef.current!);
    const newPoints = [...value];
    
    // X 约束: 不能越过相邻点 (单调递增)
    const minX = draggingIndex > 0 ? value[draggingIndex - 1][0] + 0.01 : 0;
    const maxX = draggingIndex < value.length - 1 ? value[draggingIndex + 1][0] - 0.01 : 1;
    
    newPoints[draggingIndex] = [
      Math.max(minX, Math.min(maxX, pos.x)),
      Math.max(0, Math.min(1, pos.y)),
    ];
    
    onChange(newPoints);
  };
  
  return (
    <canvas
      ref={canvasRef}
      width={180}
      height={180}
      onMouseDown={handleMouseDown}
      onMouseMove={handleMouseMove}
      onMouseUp={() => setDraggingIndex(null)}
      onDoubleClick={handleReset}
      onContextMenu={handleDeletePoint}
    />
  );
}
```

### 交互规则

| 操作 | 行为 |
|------|------|
| 点击曲线 | 在点击位置添加控制点 |
| 拖拽控制点 | 移动点位置, X 单调递增约束 |
| 右键点击点 | 删除该点 (至少保留 2 个端点) |
| 双击画布 | 恢复线性对角线 |
| 通道切换 | 选项卡式选择 RGB / R / G / B, 各自独立曲线 |
| 直方图叠加 | 可选显示当前图像的通道直方图 (灰色半透明) |

### 预设曲线

| 预设 | 效果 | 控制点 |
|------|------|--------|
| 线性 | 无调整 | `[[0,0], [1,1]]` |
| S 曲线 | 增加对比度 | `[[0,0], [0.25,0.15], [0.75,0.85], [1,1]]` |
| 强对比 | 强烈对比 | `[[0,0], [0.35,0.2], [0.65,0.8], [1,1]]` |
| 提亮阴影 | 提亮暗部 | `[[0,0.1], [0.5,0.55], [1,1]]` |
| 压暗高光 | 压暗亮部 | `[[0,0], [0.5,0.45], [1,0.9]]` |

---

## 专用控件说明

### MaskHlsWidget — HSL 蒙版

用于基于 HSL 色彩范围的局部蒙版控制:

- 色相范围选择: 双滑块环形 (0-360度)
- 饱和度范围: 双滑块 (0-100%)
- 明度范围: 双滑块 (0-100%)
- 柔和度: 单滑块 (0-100%), 控制过渡羽化
- 预览: 画布上高亮蒙版区域

### LensfunWidget — 镜头校正

用于镜头畸变/色差/暗角校正:

- 镜头型号选择器: 数据库搜索 + 下拉选择
- 畸变校正量: 滑块 (-100 到 +100)
- 色差校正量: 滑块 (0 到 100)
- 暗角校正量: 滑块 (0 到 100)
- 自动检测按钮: 根据 EXIF 数据自动匹配镜头

### RectangleWidget — 矩形选区

用于裁剪区域选择:

- X/Y 坐标: NumberWidget (整数, 像素)
- 宽/高: NumberWidget (整数, 像素)
- 固定比例锁: BoolWidget (锁定宽高比)
- 画布覆盖: 在 PreviewCanvas 上叠加矩形覆盖, 可拖拽调整

### BrushWidget — 笔刷

用于局部调整笔刷:

- 笔刷大小: 滑块 (1-500px)
- 硬度: 滑块 (0-100%)
- 流量: 滑块 (0-100%)
- 密度: 滑块 (0-100%)
- 叠加模式: Enum (添加/减去/交集)
- 画布预览: 笔刷光标显示大小/硬度预览

---

## Widget 性能优化

### 防抖策略

```typescript
// 不同 Widget 类型使用不同的 debounce 间隔
const DEBOUNCE_MAP: Record<WidgetKind, number> = {
  [WidgetKind.Slider]:    50,   // 拖拽中
  [WidgetKind.Number]:    100,
  [WidgetKind.Enum]:      100,
  [WidgetKind.Bool]:      100,
  [WidgetKind.Curve]:     50,   // 曲线拖拽
  [WidgetKind.Color]:     50,   // 颜色拖拽
  [WidgetKind.Path]:      0,    // 即时
  // ... 其余使用默认 300
};

function useWidgetDebounce(kind: WidgetKind) {
  const store = useSettingsStore((s) => s.settings.smart_debounce_ms);
  const base = DEBOUNCE_MAP[kind] ?? 300;
  return math.max(base, store);  // 取用户设置的兜底值
}
```

### 重渲染优化

```typescript
// SliderWidget 使用 React.memo 防止父组件重渲染传导
const SliderWidget = React.memo(function SliderWidget(props: SliderWidgetProps) {
  // ... 组件实现
}, (prev, next) => {
  // 仅值变化时重渲染
  return prev.value === next.value 
    && prev.disabled === next.disabled;
});
```

---

## Widget 扩展机制

### 添加新 Widget 的步骤

1. 在 `types/widgets.ts` 的 `WidgetKind` 枚举中添加新变体
2. 后端 schema 为参数设置 `widget` 字段为新变体
3. 实现新的 Widget 组件
4. 在 `registry.ts` 的 `WIDGET_MAP` 中添加映射
5. 在 `schemaToParamRows()` 的 `inferWidgetKind()` 中添加推断逻辑 (可选)

```typescript
// 示例: 添加一个新的 HistogramWidget
enum WidgetKind {
  // ... 现有
  Histogram = 'histogram',
}

// registry.ts
const WIDGET_MAP = {
  // ... 现有
  [WidgetKind.Histogram]: HistogramWidget,
};

// schema 中使用:
// { "param": { "type": "object", "widget": "histogram" } }
```
