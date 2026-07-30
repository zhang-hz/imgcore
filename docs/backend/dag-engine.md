# imgcore-dag：有向无环图引擎

## 概述

`imgcore-dag` 是 PhotoPipeline 的处理编排核心，提供了一个通用的有向无环图（DAG）执行引擎。用户对图像的编辑操作（裁剪、色彩调整、滤镜、局部调整等）被建模为一个节点图的拓扑执行——每个节点代表一个算子（operator），每条边代表数据的流动和依赖关系。

传统的图像编辑应用使用线性滤镜栈（如 Photoshop 的调整图层），这种模型简单但缺乏灵活性：不能实现分支流程、不能在不同处理路径间共享中间结果、不能高效处理局部编辑蒙版的依赖关系。DAG 模型解决了这些问题——它让管线拓扑更加灵活，也支持了节点复用和惰性求值等高级优化。

## DAG 结构

### Graph 定义

```rust
pub struct Graph {
    nodes: Vec<Node>,
    edges: Vec<Edge>,
    metadata: GraphMetadata,
}
```

`Graph` 是整个 DAG 的容器。节点和边都存储在 `Vec` 中，除了按索引快速访问外，也维护了邻接表以支持高效的图遍历操作。

### Node

```rust
pub struct Node {
    pub id: NodeId,
    pub kind: NodeKind,
    pub operator_id: Option<OperatorId>,
    pub config: NodeConfig,
    pub metadata: NodeMetadata,
    pub state: NodeState,
}

pub type NodeId = u32;
```

`NodeId` 是 `u32` 类型，在单个 Graph 内唯一。节点的主要类型由 `NodeKind` 决定：

```rust
pub enum NodeKind {
    /// 输入节点（加载图像、创建空白画布等）
    Input,
    /// 算子节点（应用具体处理操作）
    Operator,
    /// 输出节点（导出、打印、渲染预览）
    Output,
    /// 分组节点（逻辑容器，不执行任何操作）
    Group,
    /// 蒙版节点（提供局部编辑的蒙版数据）
    Mask,
    /// 参数节点（提供常量参数数据，如曲线点集）
    Parameter,
    /// 注释节点（仅用于文档说明）
    Annotation,
}
```

每个节点还维护运行时状态：

```rust
pub enum NodeState {
    /// 尚未准备就绪
    Pending,
    /// 输入已就绪，等待执行
    Ready,
    /// 正在执行中
    Running,
    /// 执行完成，输出可用
    Completed,
    /// 执行失败
    Failed { error: String },
    /// 已被用户禁用，在拓扑执行中跳过
    Disabled,
}
```

### Edge

边表示节点之间的数据依赖关系：

```rust
pub struct Edge {
    pub id: EdgeId,
    pub source: NodeId,
    pub source_port: PortId,
    pub target: NodeId,
    pub target_port: PortId,
    pub kind: EdgeKind,
}

pub type EdgeId = u32;
pub type PortId = u16;
```

`EdgeKind` 描述了边的语义：

```rust
pub enum EdgeKind {
    /// 主数据流（图像缓冲区传递）
    Data,
    /// 蒙版数据流
    Mask,
    /// 参数数据流（如滑块数值、曲线点）
    Parameter,
    /// 控制流（执行顺序触发，无需数据传递）
    Control,
}
```

### Port

每个节点的输入和输出通过端口（Port）进行连接：

```rust
pub struct Port {
    pub id: PortId,
    pub name: String,
    pub direction: PortDirection,
    pub data_type: DataType,
    pub required: bool,
}

pub enum PortDirection {
    Input,
    Output,
}

pub enum DataType {
    Image,        // ImageBuffer
    Mask,         // ImageBuffer (单通道)
    Number,       // f64
    Color,        // [f64; 4]
    Point,        // [f64; 2]
    Curve,        // Vec<(f64, f64)>
    Histogram,    // HistogramData
    Metadata,     // MetadataMap
    Any,          // 任意类型（运行时检查）
}
```

## 图合法性验证

在 Graph 被提交执行之前，必须通过严格的合法性验证。验证分为三个级别：

### 结构验证（编译时检查）

```rust
pub struct ValidationEngine {
    rules: Vec<Box<dyn ValidationRule>>,
}

pub trait ValidationRule: Send + Sync {
    fn name(&self) -> &'static str;
    fn check(&self, graph: &Graph) -> Vec<ValidationError>;
}
```

内置规则包括：

| 规则 | 描述 | 严重级别 |
|------|------|----------|
| `AcyclicCheck` | 检测并报告所有环 | Error |
| `ConnectedCheck` | 确保所有节点可达（除了标记为孤立的） | Warning |
| `PortCompatCheck` | 验证连接端口的类型兼容性 | Error |
| `RequiredPortCheck` | 确保所有必填端口都有连接 | Error |
| `DuplicateEdgeCheck` | 检测重复边 | Warning |
| `UniqueIdCheck` | 确保节点/边 ID 唯一 | Error |
| `DimensionConsistency` | 检查尺寸约束一致性 | Warning |

### 拓扑排序

只有通过验证的图才能进行拓扑排序以确定执行顺序：

```rust
impl Graph {
    /// 返回拓扑排序后的节点序列
    pub fn topological_sort(&self) -> Result<Vec<NodeId>, TopoError> {
        let mut in_degree = HashMap::new();
        let mut adjacency = HashMap::new();

        // 计算入度
        for edge in &self.edges {
            *in_degree.entry(edge.target).or_insert(0) += 1;
            adjacency.entry(edge.source)
                .or_insert_with(Vec::new)
                .push(edge.target);
        }

        // Kahn 算法
        let mut queue: VecDeque<_> = self.nodes.iter()
            .filter(|n| in_degree.get(&n.id).copied().unwrap_or(0) == 0)
            .map(|n| n.id)
            .collect();

        let mut sorted = Vec::with_capacity(self.nodes.len());
        while let Some(node) = queue.pop_front() {
            sorted.push(node);
            if let Some(neighbors) = adjacency.get(&node) {
                for &neighbor in neighbors {
                    let deg = in_degree.get_mut(&neighbor).unwrap();
                    *deg -= 1;
                    if *deg == 0 {
                        queue.push_back(neighbor);
                    }
                }
            }
        }

        if sorted.len() != self.nodes.len() {
            return Err(TopoError::CycleDetected);
        }
        Ok(sorted)
    }
}
```

该实现使用 Kahn 算法，时间复杂度为 O(V + E)。如果检测到环，返回 `TopoError::CycleDetected`，附带环中的节点路径以帮助用户调试。

### 运行时验证

除了执行前的结构验证，在运行时还会进行：

- **数据可用性检查**：确保上游节点的输出数据在依赖它的下游节点执行前已经可用。
- **类型擦除检查**：对于 `DataType::Any` 端口，在连接时验证实际数据类型的运行时兼容性。
- **尺寸兼容性**：对于图像操作，检查输入输出尺寸是否匹配算子预期。

## 执行引擎

### Executor

`Executor` 是 DAG 的执行运行时，管理整个执行生命周期：

```rust
pub struct Executor {
    graph: Arc<RwLock<Graph>>,
    execution_order: Vec<NodeId>,
    context: ExecutionContext,
    progress: ProgressTracker,
    cancellation: CancellationToken,
}

impl Executor {
    /// 执行整个图
    pub fn execute(&mut self) -> Result<ExecutionResult, ExecError>;

    /// 执行单个节点及其依赖（惰性求值）
    pub fn execute_node(&mut self, node_id: NodeId) -> Result<NodeResult, ExecError>;

    /// 执行从指定节点开始的子图
    pub fn execute_subgraph(&mut self, root: NodeId) -> Result<ExecutionResult, ExecError>;
}
```

### 执行流程

```mermaid
flowchart TD
    A[验证图合法性] --> B{通过?}
    B -->|是| C[拓扑排序]
    B -->|否| Z[返回验证错误]
    C --> D[初始化执行上下文]
    D --> E[遍历排序后的节点]
    E --> F{节点启用?}
    F -->|否| E
    F -->|是| G[收集上游输出]
    G --> H[实例化算子]
    H --> I[注入输入数据]
    I --> J[执行算子]
    J --> K{成功?}
    K -->|是| L[缓存输出<br/>更新节点状态]
    K -->|否| M[记录错误<br/>决定终止策略]
    L --> N{还有节点?}
    M --> N
    N -->|是| E
    N -->|否| O[汇总执行结果]
    O --> P[返回]
```

### 执行上下文

`ExecutionContext` 在单次执行中共享状态：

```rust
pub struct ExecutionContext {
    /// 节点输出缓存
    pub outputs: HashMap<NodeId, NodeOutput>,
    /// 内存预算（字节）
    pub memory_budget: usize,
    /// 当前已用内存（字节）
    pub memory_used: AtomicUsize,
    /// 全局配置（来自 imgcore-state）
    pub config: Arc<AppConfig>,
    /// 资源管理器（缓存、线程池等）
    pub resources: ResourceManager,
    /// 执行策略
    pub strategy: ExecutionStrategy,
}
```

### 执行策略

`ExecutionStrategy` 控制执行流程的细节：

```rust
pub struct ExecutionStrategy {
    /// 遇到失败时的行为
    pub on_failure: FailureBehavior,
    /// 是否启用并行执行
    pub parallel: bool,
    /// 是否启用惰性求值
    pub lazy: bool,
    /// 最大并发节点数
    pub max_concurrency: usize,
}

pub enum FailureBehavior {
    /// 立即终止整个执行
    Abort,
    /// 跳过失败的节点，继续执行其余节点
    SkipAndContinue,
    /// 仅对有依赖关系的节点终止
    AbortDependents,
}
```

## 脏追踪

脏追踪（Dirty Tracking）是 DAG 引擎的关键优化功能。它确保当某个节点的参数发生变化时，只有受影响的后续节点被重新执行，而不是整个图。

### 脏标记机制

```rust
impl Graph {
    /// 标记节点为"脏"（其输出需要重新计算）
    pub fn mark_dirty(&mut self, node_id: NodeId) {
        // 广度优先传播脏标记到所有下游
        let mut queue = VecDeque::new();
        queue.push_back(node_id);

        while let Some(current) = queue.pop_front() {
            if let Some(node) = self.node_mut(current) {
                if node.metadata.dirty {
                    continue; // 已经标记，避免重复
                }
                node.metadata.dirty = true;
                node.state = NodeState::Pending;
            }

            // 找到所有下游节点
            for edge in &self.edges {
                if edge.source == current {
                    queue.push_back(edge.target);
                }
            }
        }
    }
}
```

当一个节点被标记为脏时，其状态重置为 `Pending`，并且所有下游节点（直接或间接依赖它的节点）也都被递归标记为脏。这样，当再次执行时，引擎只重新执行被标记为脏的节点及其依赖链。

### 选择性执行

在执行时，引擎跳过所有状态为 `Completed` 的节点——只有 `Pending` 状态的节点会被执行：

```rust
impl Executor {
    fn should_execute(&self, node_id: NodeId) -> bool {
        let graph = self.graph.read().unwrap();
        let node = graph.node(node_id).unwrap();

        match node.state {
            NodeState::Pending => true,
            NodeState::Disabled => false,
            _ => false, // Completed, Failed 等都不重新执行
        }
    }
}
```

### 变更传播示例

```
用户调整"亮度"节点的参数从 50 到 70：

亮度 ----------> 对比度 ----------> 输出
 |                                     |
 |  mark_dirty()                        |
 +-----> 亮度  → Pending              |
         mark_dirty(亮度)               |
                    ↓                   |
         对比度 → Pending              |
                    ↓                   |
         输出 → Pending                |

重新执行时只执行这三个节点（其他节点保持 Completed）
```

## 序列化与反序列化

Graph 需要通过 `serde` 支持序列化以实现会话持久化和跨进程通信：

```rust
#[derive(Serialize, Deserialize)]
pub struct Graph {
    nodes: Vec<Node>,
    edges: Vec<Edge>,
    metadata: GraphMetadata,
}
```

反序列化后会再次触发图合法性验证，以确保加载的图不会包含无效的配置。

### 向后兼容

Graph 的序列化格式包含版本信息：

```rust
pub struct GraphMetadata {
    pub version: SemVer,
    pub created_at: DateTime<Utc>,
    pub modified_at: DateTime<Utc>,
    pub app_version: SemVer,
    pub custom: HashMap<String, String>,
}
```

版本迁移通过 `GraphMigration` trait 实现：

```rust
pub trait GraphMigration: Send + Sync {
    fn from_version(&self) -> &'static str;
    fn to_version(&self) -> &'static str;
    fn migrate(&self, graph: &mut Graph) -> Result<(), MigrationError>;
}
```

## 与 imgcore-ops 的集成

DAG 节点中的算子（`OperatorId`）连接到 `imgcore-ops-builtin` 和 `imgcore-ops-sdk` 中注册的算子实现：

```rust
impl Executor {
    fn instantiate_operator(&self, operator_id: OperatorId) -> Result<Box<dyn Operator>, ExecError> {
        let registry = self.context.resources.op_registry();
        registry.create(operator_id)
    }
}
```

执行时，从算子注册表中获取对应算子的实例，将节点的配置和上游输入注入到算子中，调用算子的 `execute` 方法，然后将输出缓存到执行上下文。

## 与其他模块的交互

```mermaid
flowchart TD
    subgraph "imgcore-dag"
        G[Graph]
        EX[Executor]
        VE[ValidationEngine]
        TS[Topological Sort]
        DT[Dirty Tracking]
    end

    subgraph "外部模块"
        OPS[imgcore-ops-builtin<br/>imgcore-ops-sdk<br/>算子实现]
        STATE[imgcore-state<br/>会话持久化]
        TASKS[imgcore-tasks<br/>异步任务调度]
        UI[TUI / GUI<br/>用户界面]
    end

    UI -->|"添加/删除/连接节点"| G
    UI -->|"修改参数"| G
    UI -->|"触发执行"| EX
    G -->|"验证"| VE
    VE --> TS
    EX -->|"算子实例化"| OPS
    EX -->|"提交任务"| TASKS
    G -->|"序列化"| STATE
    DT -->|"选择性执行"| EX
```

## 高级特性

### 子图（SubGraph）

子图是 `Group` 类型节点的扩展，允许将一组节点折叠为一个逻辑单元：

```rust
pub struct SubGraph {
    pub graph: Graph,
    pub exposed_inputs: Vec<PortMapping>,
    pub exposed_outputs: Vec<PortMapping>,
}
```

子图可以嵌套，允许创建复杂的编辑模板。子图的内部节点在外部看来不可见，只有暴露的输入输出端口参与外部连接。

### 撤消/重做支持

Graph 的操作通过命令模式实现，以支持撤消/重做：

```rust
pub trait GraphCommand {
    fn execute(&self, graph: &mut Graph);
    fn undo(&self, graph: &mut Graph);
    fn name(&self) -> &'static str;
}
```

### 节点组中的并行执行

在 `ExecutionStrategy::parallel = true` 时，引擎会分析拓扑排序中同一层级（所有上游已完成）的节点是否可以并行执行。独立的节点会通过 `imgcore-tasks` 模块提交到线程池并行处理。

## 代码规模估算

| 组件 | 预计行数 |
|------|----------|
| `Graph` / `Node` / `Edge` 定义 | ~350 |
| 端口系统 | ~200 |
| 图合法性验证 | ~500 |
| 拓扑排序 | ~200 |
| 执行引擎 | ~700 |
| 脏追踪 | ~300 |
| 序列化与迁移 | ~400 |
| 子图支持 | ~350 |
| 撤消/重做 | ~250 |
| 测试 | ~600 |
| **合计** | **~3,850** |

## 性能目标

| 场景 | 目标性能 |
|------|----------|
| 验证含 100 个节点的图 | < 5 ms |
| 拓扑排序（100 节点，200 边） | < 1 ms |
| 脏标记传播（50 下游节点） | < 0.5 ms |
| 序列化 100 节点图 | < 2 ms |
| 反序列化 + 验证 | < 5 ms |
| 并行执行加速比（4 核） | > 3.2x |
