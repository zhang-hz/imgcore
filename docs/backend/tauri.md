# imgcore-tui：终端界面、命令系统、事件与诊断

## 概述

`imgcore-tui`（也称为 `imgcore-tui`）是 PhotoPipeline 的终端用户界面层，构建在 Tauri 之上。

> ⚠️ **v1 架构说明**：本文档描述的是基于 `ratatui` 终端框架的旧版 TUI 键盘命令系统（`Command` 枚举），**与 v2 API 的 Tauri IPC `invoke` 命令体系是两套独立的系统**。v2 IPC API 参考请见 [API 参考文档](/api/imgcore-api-reference)。

TUI 层提供 22 个键盘命令（commands）、6 种终端事件（events）、初始化与日志追踪（tracing）基础设施。

虽然 PhotoPipeline 最终会提供 GUI（GTK/Qt）和 Web 界面，但 TUI 是首个可用的交互层，也是开发阶段的主要调试工具。TUI 的设计目标是提供完整的照片编辑体验——从文件浏览、参数调整到处理管线可视化——全部在终端中完成。

## 整体架构

```mermaid
flowchart TD
    subgraph "imgcore-tui（Tauri 框架）"
        APP[App 入口<br/>初始化]
        CMD[命令系统 (v1 TUI)<br/>22 个键盘命令]
        EVT[事件系统<br/>6 种事件]
        TRC[Tracing 初始化<br/>日志与诊断]
        WID[Widget 渲染<br/>Schema 驱动]
    end

    subgraph "后端模块"
        STATE[imgcore-state]
        DAG[imgcore-dag]
        IO[imgcore-io]
        THUMB[imgcore-thumb]
        TASKS[imgcore-tasks]
        PLUGIN[imgcore-plugin]
        META[imgcore-meta]
    end

    subgraph "用户交互"
        KB[键盘输入]
        MOUSE[鼠标事件]
        DISPLAY[终端渲染]
    end

    KB --> CMD
    MOUSE --> CMD
    CMD -->|调用| DAG
    CMD -->|调用| STATE
    CMD -->|调用| IO
    CMD -->|调用| THUMB
    CMD -->|调用| PLUGIN
    DAG -->|状态变更| EVT
    TASKS -->|进度| EVT
    EVT -->|更新| WID
    WID --> DISPLAY
    APP --> TRC
    APP -->|初始化| CMD
    APP -->|初始化| EVT
    APP -->|初始化| WID
```

## 应用初始化

### main.rs 入口

```rust
fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 1. 初始化 tracing（日志）
    TracingInitializer::init()?;

    // 2. 加载配置
    let config = AppConfig::load()?;

    // 3. 初始化后端模块
    let state_mgr = StateManager::new(&config)?;
    let io_mgr = FormatManager::new();
    let thumb_mgr = ThumbnailManager::new(config.thumbnail(), TaskManager::new(num_cpus::get()));
    let plugin_mgr = PluginManager::new(default_plugin_paths());

    // 4. 创建 DAG 引擎
    let dag_engine = DAGEngine::new(config.processing());

    // 5. 初始化 TUI
    let mut terminal = ratatui::init();
    let app = App::new(
        state_mgr,
        io_mgr,
        thumb_mgr,
        plugin_mgr,
        dag_engine,
    );

    // 6. 运行主循环
    let result = app.run(&mut terminal);

    // 7. 清理
    ratatui::restore();
    result
}
```

### 初始化顺序

1. **Tracing**：最先初始化，确保所有后续操作的日志可捕获。
2. **文件系统**：设置数据目录、缓存目录，确保目录结构存在。
3. **配置**：加载用户设置，检测硬件环境。
4. **状态管理**：打开 SQLite 数据库，恢复会话。
5. **插件系统**：扫描并加载启用的插件。
6. **缩略图系统**：重建缓存索引。
7. **TUI**：初始化 ratatui 终端，开始事件循环。

## 命令系统（v1 TUI 键盘命令，22 个）

> **系统标识**：此 `Command` 枚举是 TUI (ratatui) 的键盘输入命令，**不是** v2 IPC invoke 命令。两套系统共用 `imgcore-tui` crate 但职责不同：TUI 命令处理键盘输入，v2 命令处理前端 IPC 请求。

TUI 提供了 22 个命令，覆盖文件管理、编辑操作、导航和系统管理。

### 命令定义

```rust
pub enum Command {
    // ─── 文件操作（5 个）───
    OpenFile,            // 打开图像文件
    SaveFile,            // 保存当前编辑
    SaveAs,              // 另存为
    ExportImage,         // 导出为指定格式
    BatchExport,         // 批量导出

    // ─── 导航（4 个）───
    NextImage,           // 下一张
    PrevImage,           // 上一张
    ZoomIn,              // 放大
    ZoomOut,             // 缩小

    // ─── 编辑（5 个）───
    Undo,                // 撤消
    Redo,                // 重做
    ResetImage,          // 重置为原始
    ToggleBeforeAfter,   // 原始/编辑对比
    ApplyOperator,       // 应用算子

    // ─── 管线（3 个）───
    AddNode,             // 添加节点到 DAG
    RemoveNode,          // 移除节点
    ToggleNode,          // 启用/禁用节点

    // ─── 查看（3 个）───
    ToggleFilmstrip,     // 切换胶片条显示
    ToggleHistogram,     // 切换直方图显示
    ToggleMetadata,      // 切换元数据面板

    // ─── 系统（2 个）───
    Quit,                // 退出
    DebugInfo,           // 显示调试信息
}
```

### 命令处理器

每个命令有一个对应的处理器函数：

```rust
pub trait CommandHandler {
    type Context;
    fn execute(&self, cmd: &Command, ctx: &mut Self::Context) -> Result<CommandResult, TuiError>;
    fn keybinding(&self, cmd: &Command) -> Option<KeyBinding>;
    fn description(&self, cmd: &Command) -> &'static str;
}
```

### 快捷键映射

```rust
pub struct KeyBindings {
    bindings: HashMap<KeyEvent, Command>,
}

impl KeyBindings {
    pub fn defaults() -> Self {
        let mut b = HashMap::new();

        // 文件操作
        b.insert(Key::Ctrl('o').into(), Command::OpenFile);
        b.insert(Key::Ctrl('s').into(), Command::SaveFile);
        b.insert(Key::Ctrl('S').into(), Command::SaveAs);     // Ctrl+Shift+S
        b.insert(Key::Ctrl('e').into(), Command::ExportImage);

        // 导航
        b.insert(Key::Right.into(), Command::NextImage);
        b.insert(Key::Left.into(), Command::PrevImage);
        b.insert(Key::Ctrl('=').into(), Command::ZoomIn);
        b.insert(Key::Ctrl('-').into(), Command::ZoomOut);

        // 编辑
        b.insert(Key::Ctrl('z').into(), Command::Undo);
        b.insert(Key::Ctrl('y').into(), Command::Redo);
        b.insert(Key::Ctrl('r').into(), Command::ResetImage);
        b.insert(Key::Tab.into(), Command::ToggleBeforeAfter);

        // 管线
        b.insert(Key::Enter.into(), Command::ApplyOperator);
        b.insert(Key::Delete.into(), Command::RemoveNode);

        // 查看
        b.insert(Key::Char('f').into(), Command::ToggleFilmstrip);
        b.insert(Key::Char('h').into(), Command::ToggleHistogram);
        b.insert(Key::Char('m').into(), Command::ToggleMetadata);

        // 系统
        b.insert(Key::Ctrl('q').into(), Command::Quit);
        b.insert(Key::F1.into(), Command::DebugInfo);

        Self { bindings: b }
    }

    pub fn handle_key(&self, key: KeyEvent) -> Option<Command> {
        self.bindings.get(&key).cloned()
    }
}
```

快捷键映射支持用户自定义，存储在 `settings.json` 的 `keybindings` 节中。

### 命令示例：OpenFile

```rust
impl CommandHandler for OpenFileHandler {
    fn execute(&self, _cmd: &Command, ctx: &mut AppContext) -> Result<CommandResult, TuiError> {
        // 1. 显示文件选择器
        let path = ctx.file_selector.pick()?;

        // 2. 通过 imgcore-io 打开文件
        let format = ctx.io_mgr.guess_format(&path)
            .ok_or(TuiError::UnsupportedFormat)?;
        let mut decoder = ctx.io_mgr.create_decoder(format)?;
        let info = decoder.open()?;

        // 3. 创建新的 DAG 会话
        let graph = ctx.dag_engine.create_graph_for_file(&path);
        ctx.session = Some(Session::new(path, graph));

        // 4. 更新视图
        ctx.view.set_image(info.width, info.height);

        // 5. 请求首次渲染
        ctx.dag_engine.request_render()?;

        Ok(CommandResult::FileOpened { path, info })
    }

    fn keybinding(&self, _cmd: &Command) -> Option<KeyBinding> {
        Some(KeyBinding::new(Key::Ctrl('o')))
    }

    fn description(&self, _cmd: &Command) -> &'static str {
        "打开图像文件进行编辑"
    }
}
```

## 事件系统（6 种事件）

事件系统是后端状态变更到 UI 更新的桥梁：

```rust
pub enum AppEvent {
    /// 文件已加载（解码完成，准备渲染）
    FileLoaded {
        path: PathBuf,
        info: ImageInfo,
    },

    /// 预览已更新（DAG 引擎完成重新渲染）
    PreviewUpdated {
        node_id: Option<NodeId>,
        duration: Duration,
    },

    /// 任务进度变更
    TaskProgress {
        task_id: TaskId,
        task_name: &'static str,
        progress: f32,
    },

    /// 文件库变更（新增/修改/删除文件）
    LibraryChanged {
        change_type: LibraryChangeType,
        paths: Vec<PathBuf>,
    },

    /// 配置变更
    ConfigChanged {
        key: ConfigKey,
        old_value: Option<ConfigValue>,
        new_value: ConfigValue,
    },

    /// 插件加载/卸载
    PluginEvent {
        plugin_id: PluginId,
        event_type: PluginEventType,
    },
}
```

### 事件总线

```rust
pub struct EventBus {
    sender: broadcast::Sender<AppEvent>,
}

impl EventBus {
    pub fn new() -> Self {
        let (sender, _) = broadcast::channel(256);
        Self { sender }
    }

    pub fn publish(&self, event: AppEvent) {
        if let Err(e) = self.sender.send(event) {
            log::warn!("Event bus full, dropping event: {:?}", e);
        }
    }

    pub fn subscribe(&self) -> broadcast::Receiver<AppEvent> {
        self.sender.subscribe()
    }
}
```

### 事件到 UI 的映射

```mermaid
flowchart TD
    subgraph "后端事件源"
        DAG[imgcore-dag<br/>预览完成]
        TASK[imgcore-tasks<br/>进度]
        STATE[imgcore-state<br/>库/配置]
        PLUGIN[imgcore-plugin<br/>状态]
    end

    subgraph "EventBus"
        EB[EventBus<br/>broadcast::channel]
    end

    subgraph "UI 响应"
        A[更新预览区域]
        B[更新进度条]
        C[刷新文件列表]
        D[更新设置面板]
        E[显示插件通知]
    end

    DAG -->|PreviewUpdated| EB
    TASK -->|TaskProgress| EB
    STATE -->|LibraryChanged| EB
    STATE -->|ConfigChanged| EB
    PLUGIN -->|PluginEvent| EB

    EB -->|路由| A
    EB -->|路由| B
    EB -->|路由| C
    EB -->|路由| D
    EB -->|路由| E
```

## 主循环

TUI 使用经典的事件循环模式：

```rust
impl App {
    fn run(&mut self, terminal: &mut Terminal<impl Backend>) -> Result<(), TuiError> {
        let mut event_rx = self.event_bus.subscribe();
        let mut last_render = Instant::now();

        loop {
            // 1. 渲染 UI
            if last_render.elapsed() >= MIN_RENDER_INTERVAL {
                terminal.draw(|f| self.ui.render(f))?;
                last_render = Instant::now();
            }

            // 2. 处理事件（非阻塞）
            match self.poll_event(Duration::from_millis(16))? {
                PollResult::Key(key) => {
                    if let Some(cmd) = self.keybindings.handle_key(key) {
                        if cmd == Command::Quit {
                            break;
                        }
                        self.execute_command(cmd)?;
                    }
                }
                PollResult::Mouse(event) => {
                    self.handle_mouse(event)?;
                }
                PollResult::AppEvent(event) => {
                    self.handle_app_event(event);
                }
                PollResult::Timeout => {}
            }

            // 3. 处理待处理的异步结果
            self.process_async_results()?;
        }

        Ok(())
    }
}
```

### 轮询策略

```rust
impl App {
    fn poll_event(&self, timeout: Duration) -> Result<PollResult, TuiError> {
        // 同时轮询键盘输入和应用事件
        if crossterm::event::poll(timeout)? {
            if let crossterm::event::Event::Key(key) = crossterm::event::read()? {
                return Ok(PollResult::Key(key));
            }
            if let crossterm::event::Event::Mouse(event) = crossterm::event::read()? {
                return Ok(PollResult::Mouse(event));
            }
        }

        // 检查事件总线的应用事件
        match self.event_rx.try_recv() {
            Ok(event) => Ok(PollResult::AppEvent(event)),
            Err(TryRecvError::Empty) => Ok(PollResult::Timeout),
            Err(TryRecvError::Lagged(n)) => {
                log::warn!("Event bus lagged by {} events", n);
                Ok(PollResult::Timeout)
            }
            Err(TryRecvError::Closed) => Err(TuiError::EventBusClosed),
        }
    }
}
```

## UI 布局

### 标准布局

```
┌──────────────┬─────────────────────────┬──────────────┐
│  文件浏览器    │      预览区域            │   参数面板    │
│  (FileNav)   │    (Preview)            │  (ParamPanel)│
│              │                         │              │
│  dir1/       │    [图像预览]            │  亮度: ──●── │
│  dir2/       │                         │  对比度:─●── │
│  img001.jpg  │                         │  色温:  ──●── │
│  img002.jpg  │                         │              │
│  img003.jpg  │                         │  ┌────────┐ │
│              │                         │  │ 直方图  │ │
├──────────────┴─────────────────────────┴──────────────┤
│  胶片条 (Filmstrip)                                    │
│  [img01][img02][img03][img04][img05][img06]           │
├────────────────────────────────────────────────────────┤
│  状态栏: "img003.jpg  |  4000x3000  |  ISO 800  |  +2EV"│
└────────────────────────────────────────────────────────┘
```

布局分为五个区域：
- **FileNav**（左）：文件系统树或文件库浏览器。
- **Preview**（中）：当前编辑图像的主预览。
- **ParamPanel**（右）：当前选中算子的参数控件（由 `imgcore-schema` 生成）。
- **Filmstrip**（底）：文件浏览器中当前目录的缩略图水平排列。
- **StatusBar**（底边）：当前文件信息和操作状态的摘要。

## Tracing 初始化

### 初始化和配置

```rust
pub struct TracingInitializer;

impl TracingInitializer {
    pub fn init() -> Result<(), TracingError> {
        // 日志输出到三个目标：
        // 1. 文件中（完整详细日志，用于诊断）
        // 2. 终端（用户可见的重要信息）
        // 3. 内存缓冲区（最近的 1000 条日志，调试面板中使用）

        let log_dir = get_log_dir()?;
        let file_appender = tracing_appender::rolling::daily(&log_dir, "photopipeline.log");
        let (non_blocking_file, _guard) = tracing_appender::non_blocking(file_appender);

        let subscriber = tracing_subscriber::registry()
            // 文件日志：完整详细（trace 级别）
            .with(
                tracing_subscriber::fmt::layer()
                    .with_writer(non_blocking_file)
                    .with_ansi(false)
                    .with_target(true)
                    .with_thread_ids(true)
                    .with_filter(EnvFilter::new("trace"))
            )
            // 终端日志：用户友好（info 级别）
            .with(
                tracing_subscriber::fmt::layer()
                    .with_writer(std::io::stderr)
                    .with_ansi(true)
                    .with_target(false)
                    .with_filter(EnvFilter::new("info"))
            )
            // 内存缓冲区：最近的 1000 条
            .with(
                MemoryBuffer::new(1000)
                    .with_filter(EnvFilter::new("debug"))
            );

        tracing::subscriber::set_global_default(subscriber)
            .map_err(|_| TracingError::AlreadyInitialized)?;

        log::info!("Tracing initialized. Log directory: {}", log_dir.display());
        Ok(())
    }
}
```

### 内存缓冲区

用于 TUI 调试面板的近实时日志显示：

```rust
pub struct MemoryBuffer {
    entries: Mutex<VecDeque<TraceEntry>>,
    max_entries: usize,
}

#[derive(Clone)]
pub struct TraceEntry {
    pub timestamp: DateTime<Utc>,
    pub level: Level,
    pub target: String,
    pub message: String,
}

impl MemoryBuffer {
    pub fn recent(&self, count: usize) -> Vec<TraceEntry> {
        let entries = self.entries.lock().unwrap();
        entries.iter().rev().take(count).cloned().collect()
    }

    pub fn filter(&self, level: LevelFilter) -> Vec<TraceEntry> {
        let entries = self.entries.lock().unwrap();
        entries.iter()
            .filter(|e| e.level >= level)
            .rev()
            .take(100)
            .cloned()
            .collect()
    }
}
```

### 调试命令

在 TUI 中按 F1 打开调试面板，可以查看：

- **日志视图**：最近 500 条日志，按级别过滤。
- **内存状态**：各模块的内存使用量。
- **任务队列**：当前排队和执行中的任务。
- **缓存统计**：缩略图缓存命中率。
- **DAG 状态**：节点数、边数、脏标记状态。
- **插件列表**：已加载的插件及其算子。

```rust
impl DebugInfoCommand {
    fn render(&self, ui: &mut Frame, app: &App) {
        let layout = ui.split();

        // 日志区域
        let logs = app.mem_buffer.filter(DebugLevelFilter);
        // 渲染日志行
        for log in logs.iter().take(50) {
            ui.render_log_line(log);
        }

        // 指标区域
        ui.render_metric("Cache Hit Ratio", format!("{:.1}%", app.thumb_mgr.stats().mem_hit_ratio * 100.0));
        ui.render_metric("Active Tasks", &app.task_mgr.snapshot().active.to_string());
        ui.render_metric("Memory (cache)", &format!("{:.1} MB", app.thumb_mgr.stats().mem_size as f64 / 1_048_576.0));
        ui.render_metric("DAG Nodes", &app.dag_engine.graph().node_count().to_string());
    }
}
```

## 与 Widget Schema 的集成

TUI 的参数面板是动态渲染的，根据当前选中算子的 `parameters()` 返回的 `Widget` 列表生成对应的 UI 控件：

```rust
impl ParamPanel {
    fn render_widget(&self, ui: &mut Frame, widget: &Widget, value: &Value, rect: Rect) {
        match widget.kind {
            WidgetKind::Slider => {
                if let Value::F64(v) = value {
                    let range = widget.constraints.range.as_ref().unwrap();
                    ui.render_slider(rect, *v, range.min, range.max,
                        widget.constraints.step.unwrap_or(1.0));
                }
            }
            WidgetKind::Select => {
                if let Value::String(v) = value {
                    let options = widget.constraints.options.as_ref().unwrap();
                    ui.render_select(rect, v, options);
                }
            }
            WidgetKind::Checkbox => {
                if let Value::Bool(v) = value {
                    ui.render_checkbox(rect, *v, &widget.label);
                }
            }
            WidgetKind::ColorPicker => {
                if let Value::Vec(ref channels) = value {
                    let color = [
                        channels[0] as f64,
                        channels[1] as f64,
                        channels[2] as f64,
                        channels.get(3).copied().unwrap_or(1.0) as f64,
                    ];
                    ui.render_color_picker(rect, &color);
                }
            }
            WidgetKind::CurveEditor => {
                if let Value::Curve(points) = value {
                    ui.render_curve_editor(rect, points);
                }
            }
            // ... 其他 Widget 类型
        }
    }
}
```

## 可扩展性

尽管 TUI 是终端界面，其架构为未来的 GUI 层提供了清晰的迁移路径：

- 命令系统是平台无关的：GUI 只需绑定不同的输入事件到相同的 `Command` 枚举。
- 事件总线是共享的：GUI 可以直接订阅 `AppEvent` 来更新其 UI 组件。
- Widget Schema 是声明式的：任何 UI 框架都可以基于 JSON Schema 生成控件。

## 代码规模估算

| 组件 | 预计行数 |
|------|----------|
| 应用入口与初始化 | ~200 |
| Command 枚举 + 22 个 handler (v1 TUI) | ~800 |
| 快捷键系统 | ~200 |
| EventBus + 6 种事件 | ~300 |
| 主循环（poll + render） | ~300 |
| UI 布局（5 个区域） | ~500 |
| Widget 渲染（14 种控件） | ~600 |
| Tracing 初始化 | ~200 |
| 内存缓冲区 + 调试面板 | ~350 |
| 集成测试 | ~400 |
| **合计** | **~3,850** |

## 性能目标

| 场景 | 目标性能 |
|------|----------|
| 按键响应延迟（命令执行） | < 16 ms |
| 帧渲染间隔 | < 33 ms (30fps) |
| 事件总线发布延迟 | < 0.1 ms |
| 参数调整到预览更新（端到端） | < 100 ms |
| 调试面板打开 | < 50 ms |
| 日志写入吞吐（异步） | > 10,000 条/秒 |
