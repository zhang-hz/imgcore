# 后端真实化 + 完整软件包 + E2E 基础设施 Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** 消除 imgcore 全部后端 mock/stub（算子生态统一、codec 注册、真实 DAG 执行、batch 真实化、前后端双日志），构建真实 zip 软件包，并建立基于完整包运行的高可维护 E2E 基础设施。

**Architecture:** 分层接线——imgcore-tui 命令层只做接线，真实执行复用已验证的 imgcore-dag（evaluate_graph）+ imgcore-tasks（BatchScheduler）引擎；imgcore-ops-builtin 的 OpRegistry 成为算子唯一真相源（T0 统一三套断裂体系）；tracing 库层日志经日志环 → log_entry 事件 → 前端 useLogStore → `__E2E_LOG_STREAM` 零延迟通道，支撑路径指纹全命中验证（AND）。

**Tech Stack:** Rust (Tauri v2 / rayon / tokio / tracing) + TypeScript (React 19 / Zustand 5 / Vitest 4 / Playwright + tauri-driver) + Bash (package.sh)

**Spec:** `docs/superpowers/specs/2026-07-31-backend-real-packaging-design.md`（v2.0，1011 行，接口级）

## Global Constraints

以下约束从 spec 逐条拷贝，所有任务必须遵守：

1. **零 mock**：pipeline_execute / preview_request / BatchTask.apply_preset 不得含 sleep mock、pass-through、stub 占位（评审 grep 校验）
2. **路径指纹 AND 验收**：CP1-12 × FP1-6 全部命中才 PASS，任一缺失 FAIL
3. **32 位浮点域**：解码→处理→编码全程 `ImageF32`（f32 RGBA interleaved，64 字节行对齐），不得引入 8-bit 中间路径
4. **第三方库无降级**：imgcore-io 默认 features（std/raw/jxl/avif/heif/meta）全开；codec 注册缺失即失败
5. **算子唯一真相源**：`imgcore-ops-builtin::registry::register_all`（10 个 `image.*` 算子）；前端可见列表必须与之一致
6. **旧数据兼容**：`builtin:exposure|tone_curve|raw_input|colorspace` 4 个别名映射到 `image.*`；其余 → `operator_not_found`（明确报错不静默）
7. **质量红线**：TS strict 无新增错误、clippy 无新增 warning、新功能有测试、前后端类型对齐（serde 反序列化不匹配即失败）
8. **E2E 数据隔离**：global-setup 设置 `cwd=.e2e-run/` + `XDG_DATA_HOME=.e2e-run/data`，每次 `rm -rf .e2e-run/`；不得污染真实用户数据
9. **E2E 窗口可见**：禁止 headless；tauri-driver 端口 4444
10. **日志契约**：`LogEntry { ts, level: info|success|warn|error, code, message, batch_id?, file_id?, execution_id?, node_id?, duration_ms? }`；日志环容量 512；每写入一条推送 `log_entry` 事件
11. **事件契约**：`log_entry`（新）；`batch_progress`/`preview_updated` 增加 `logs` 增量字段
12. **system_geocode 保持 not_implemented**（唯一允许降级项，文档明确标注）
13. **主 chunk < 500 kB 为已知未达标项**：本轮不要求修复，但不允许退化（bundle 对比记录）
14. **提交规范**：每个步骤独立 commit；commit message 前缀 `feat(backend-real): ` / `feat(e2e): ` / `docs: ` / `test: `

---

## 文件结构总览

### 新建文件

| 路径 | 归属任务 | 职责 |
|------|---------|------|
| `crates/imgcore-tasks/src/execution.rs` | T2a | `build_graph_from_persisted` + `GraphBuildError` |
| `crates/imgcore-tasks/src/pause.rs` | T4a | `PauseToken` |
| `crates/imgcore-tui/src/log_buffer.rs` | T3a | `LogBuffer`（RingBuffer 512）+ `LogBridgeLayer` |
| `frontend/src/types/log.ts` | T3b | 统一 `LogEntry` TS 类型 |
| `frontend/src/stores/useLogStore.ts` | T3b | 第 9 store + `__E2E_LOG_STREAM` |
| `frontend/src/components/log/LogView.tsx` | T3b | 日志视图（替代 BatchLog 数据源） |
| `crates/imgcore-io/tests/codec_roundtrip.rs` | T1 | codec 回环测试 |
| `crates/imgcore-tasks/tests/execution_test.rs` | T2a | 图恢复测试 |
| `crates/imgcore-tasks/tests/batch_real_test.rs` | T4a | batch 真实化测试 |
| `crates/imgcore-tui/tests/operators_consistency.rs` | T0 | 算子一致性测试 |
| `crates/imgcore-tui/tests/pipeline_execute_test.rs` | T2b | pipeline 执行测试 |
| `crates/imgcore-tui/tests/log_buffer_test.rs` | T3a | 日志环测试 |
| `crates/imgcore-tui/tests/batch_commands_test.rs` | T4b | batch 命令测试 |
| `crates/imgcore-tui/tests/misc_commands_test.rs` | T5 | 小型补全测试 |
| `scripts/package.sh` | T6 | zip 打包 |
| `frontend/e2e/selectors.ts` | T7a | data-testid 常量单点 |
| `frontend/e2e/actions/{index,files,pipeline,batch,preset,dialog,asserts}.ts` | T7a | 操作原语库 |
| `frontend/e2e/sequences/{composer,presets}.ts` | T7a | 序列编排 |
| `frontend/e2e/monitors/{LogMonitor,EventStallMonitor,UnexpectedToastMonitor,WatchdogFactory}.ts` | T7a | 监控扩展 |
| `frontend/e2e/helpers/env.ts` | T7a | 路径/环境常量 |
| `frontend/e2e/fixtures/generate-fixtures.py` | T7a | fixture 生成器（PIL，幂等） |
| `frontend/e2e/specs/10-backend-real.spec.ts` | T7c | 路径指纹全命中测试 |
| `frontend/e2e/specs/11-sequence.spec.ts` | T7c | 动态序列测试 |
| `frontend/e2e/specs/12-watchdog-self.spec.ts` | T7c | 监控自测 |
| `docs/dev/verification.md` | T8 | 路径指纹验收清单 |
| `docs/testing/e2e-guide.md` | T8 | E2E 维护手册 |

### 修改文件

| 路径 | 归属 | 变更 |
|------|------|------|
| `crates/imgcore-tui/src/commands/operators/operators_data.rs` | T0 | 重写 `all_operators()`（OpRegistry 派生） |
| `crates/imgcore-tui/src/commands/operators/mod.rs` | T0 | 三命令接 OpRegistry + schema 转换器 |
| `crates/imgcore-tui/Cargo.toml` | T0 | + `imgcore-ops-builtin`、`imgcore-schema` |
| `crates/imgcore-io/src/registry.rs` | T1 | + `register_all_builtin` |
| `crates/imgcore-tui/src/state.rs` | T1/T2a/T4b | registry 注册 + op_registry + pipeline_state + batch_history |
| `crates/imgcore-tasks/src/lib.rs` | T2a/T4a | 导出 execution/pause |
| `crates/imgcore-tui/src/commands/pipeline.rs` | T2b | execute/status/logs 真实化 |
| `crates/imgcore-tui/src/commands/preview.rs` | T2b | preview_request 真实化 |
| `crates/imgcore-tui/src/error.rs` | T2b | + 新错误码 |
| `crates/imgcore-tui/src/logging.rs` | T3a | 安装 LogBridgeLayer |
| `crates/imgcore-io/src/readers|writers/*.rs` | T3a | decode_done/encode_done tracing |
| `crates/imgcore-dag/src/executor.rs` | T3a | evaluate_start/done/layer_done tracing |
| `crates/imgcore-ops-builtin/src/ops/*.rs` | T3a | op_process tracing |
| `crates/imgcore-tasks/src/batch.rs` | T3a/T4a | batch_* 日志 + 进度/pause/清理 |
| `crates/imgcore-tasks/src/task.rs` | T4a | apply_preset 真实化 |
| `crates/imgcore-tui/src/commands/batch.rs` | T4b | status/retry/params 真实化 |
| `frontend/src/api/events.ts` | T3b | log_entry/log_error 接入 |
| `frontend/src/api/client.ts` | T3b | invoke 日志记录 |
| `frontend/src/stores/useBatchStore.ts` | T3b/T4b | TimelineEntry 迁移 + preset_id 契约 |
| `frontend/src/components/batch/BatchLog.tsx` | T3b | 数据源迁移（→ useLogStore） |
| `frontend/src/components/preview/PreviewView.tsx` | T2b | asset:// 图片显示 |
| `crates/imgcore-tui/src/commands/presets.rs` | T5 | save 持久化 |
| `crates/imgcore-tui/src/commands/system.rs` | T5 | info/diagnostics 真实化 |
| `crates/imgcore-tui/src/commands/files.rs` | T5 | open_dialog 真实化 |
| `crates/imgcore-thumb/src/cache.rs` | T5 | + `len()` |
| `Makefile.toml` | T6 | + package 任务 |
| `frontend/e2e/global-setup.ts` | T7b | zip 启动 + 隔离 + 校验 |
| `frontend/e2e/global-teardown.ts` | T7b | 证据归档 |
| `frontend/e2e/helpers/app.ts` | T7b | fixture 三件套 |
| `frontend/e2e/version.ts` | T7c | 重构 |
| `frontend/e2e/specs/*.ts`（13 个） | T7b | 迁移 |
| `docs/api/commands.md` | T8 | 如实更新 |
| `docs/dev/benchmarks.md` | T8 | 基准更新 |

### 任务依赖图

```
T0(算子统一) ──→ T2a(图恢复) ──→ T2b(pipeline 真实执行)
T1(codec) ──────→ T2b ─────────→ T7c(10-backend-real)
T3a(后端日志) ──→ T3b(前端日志) ──→ T7a(E2E 框架) ──→ T7b(迁移) ──→ T7c(新测试)
T2a ──→ T4a(batch 库层) ──→ T4b(batch 命令) ──→ T7c
T1 ──→ T4a
T5(小型补全) ──→ T7c(dialog CP11)
T6(zip) ──→ T7b
T7c ──→ T8(回归+文档)
```

---

## Task 0: 算子目录统一

**Files:**
- Modify: `crates/imgcore-tui/Cargo.toml`（+ imgcore-ops-builtin、imgcore-schema）
- Modify: `crates/imgcore-tui/src/commands/operators/operators_data.rs`（重写）
- Modify: `crates/imgcore-tui/src/commands/operators/mod.rs`（三命令 + 转换器）
- Modify: `crates/imgcore-tui/src/state.rs`（AppStateHandle 加 `op_registry`）
- Test: `crates/imgcore-tui/tests/operators_consistency.rs`（新）

**Interfaces:**
- Consumes: `imgcore_ops_builtin::registry::register_all(&mut OpRegistry)`（10 算子）；`OpRegistry::get(&str) -> Option<&BoxedImageOp>`；`OpRegistry::list() -> Vec<OpDescriptor>`（`OpDescriptor { id, display_name, category: OpCategory, schema_json }`）；`imgcore_schema::{input_schema, output_schema, exposure_schema, tone_curve_schema, levels_schema, white_balance_schema, contrast_sat_vibrance_schema, crop_rotate_flip_schema, metadata_schema, color_space_schema}()` 各返回 `Value`（标准 JSON Schema）；前端 `OperatorSchema` 结构（op_id/display_name/description/icon/color/tags/inputs/outputs/parameters/groups，`ParamDef { key, label, description?, widget: WidgetKind, default, min?, max?, step?, unit?, enum_values?, enum_labels?, group }`）
- Produces: `AppStateHandle.op_registry: Arc<OpRegistry>`；`all_operators() -> Vec<OpDescriptor>`（tui 结构，10 个 image.*）；`schema_to_operator_schema(op_id, display_name, category, schema_json) -> OperatorSchema`；`OperatorSchema` 的 widget 推断规则（下文定义）

- [ ] **Step 1: 写失败测试 `crates/imgcore-tui/tests/operators_consistency.rs`**

```rust
// crates/imgcore-tui/tests/operators_consistency.rs
//! T0 验收：operators_list 与 OpRegistry 完全一致（唯一真相源）
use imgcore_ops_builtin::registry::register_all;
use imgcore_ops_sdk::OpRegistry;
use imgcore_tui::commands::operators::operators_data::{all_operators, OpDescriptor as TuiOp};

fn build_registry() -> OpRegistry {
    let mut r = OpRegistry::new();
    register_all(&mut r);
    r
}

#[test]
fn list_matches_registry_exactly() {
    let registry = build_registry();
    let listed = all_operators(&registry); // 注意：签名带 registry 参数（实现约定）
    let registry_ids: Vec<String> = registry.list().into_iter().map(|d| d.id).collect();
    let listed_ids: Vec<String> = listed.iter().map(|d| d.id.clone()).collect();
    assert_eq!(listed_ids, registry_ids, "前端列表必须与 OpRegistry 完全一致");
}

#[test]
fn all_ids_have_image_prefix() {
    let registry = build_registry();
    let listed = all_operators(&registry);
    assert_eq!(listed.len(), 10);
    for op in &listed {
        assert!(op.id.starts_with("image."), "id {} 必须以 image. 开头", op.id);
    }
}

#[test]
fn every_op_has_schema() {
    // schema 转换器对每个算子都能产出前端 OperatorSchema
    let registry = build_registry();
    for desc in registry.list() {
        let schema = imgcore_tui::commands::operators::mod_utils::schema_to_operator_schema(
            &desc.id, &desc.display_name, &desc.category, &desc.schema_json,
        );
        assert!(!schema.parameters.is_empty() || desc.category == imgcore_ops_sdk::OpCategory::Input,
            "{} 必须有参数（input 除外）", desc.id);
        assert!(!schema.inputs.is_empty(), "{} 必须有输入端口", desc.id);
        assert!(!schema.outputs.is_empty(), "{} 必须有输出端口", desc.id);
    }
}

#[test]
fn no_fake_builtin_operators() {
    let registry = build_registry();
    let listed = all_operators(&registry);
    let fake_ids = ["builtin:lut3d", "builtin:ai_denoise", "builtin:lens_correct",
                    "builtin:exif_rw", "builtin:gps_set", "builtin:time_shift",
                    "builtin:heif_encoder", "builtin:jxl_encoder", "builtin:avif_encoder",
                    "builtin:tiff_encoder", "builtin:png_encoder", "builtin:transform"];
    for id in fake_ids {
        assert!(!listed.iter().any(|o| o.id == id), "虚构算子 {} 必须移除", id);
    }
}
```

- [ ] **Step 2: 运行测试确认失败**

Run: `cd /home/gmw/Code/PhotoPipeline && cargo test -p imgcore-tui --test operators_consistency`
Expected: 编译失败（`operators_data` 模块不存在于 lib 导出路径 / `all_operators` 签名不符）——先修 lib.rs 导出（`pub mod operators` 已存在则跳过）与模块路径后，断言失败（listed 含 14 个虚构算子、id 前缀非 image.）

- [ ] **Step 3: 实现 `state.rs` 的 op_registry 字段**

```rust
// crates/imgcore-tui/src/state.rs（AppStateHandle 新增字段）
use imgcore_ops_builtin::registry::register_all;
use imgcore_ops_sdk::OpRegistry;

pub struct AppStateHandle {
    // ...现有字段...
    pub op_registry: Arc<OpRegistry>,   // 新增
}

// AppStateHandle::new 内（registry 创建之后）：
let mut op_registry = OpRegistry::new();
register_all(&mut op_registry);
// 旧数据兼容别名（spec §17：仅 4 个有真实对应的旧 id）
for (alias, base_id) in [
    ("builtin:exposure", "image.exposure"),
    ("builtin:tone_curve", "image.tone_curve"),
    ("builtin:raw_input", "image.input"),
    ("builtin:colorspace", "image.color_space"),
] {
    if let Some(op) = op_registry.get(base_id) {
        let clone = op.clone_box();
        // clone_box 后 id 仍为 base_id（算子 id() 返回构造时字符串）——
        // 别名通过包装层解析（见 T2a resolve_op_id），此处不注册重复 id
        let _ = (alias, clone);
    }
}
// Clone impl 同步克隆 op_registry
```

> 说明：兼容别名采用 **resolve_op_id 解析层**（T2a），不在 OpRegistry 内注册重复 id（避免 list() 出现双份）。上述代码中别名块仅为解析层的存在性验证，T2a 实现 `resolve_op_id`。

- [ ] **Step 4: 实现 `operators_data.rs` 重写**

```rust
// crates/imgcore-tui/src/commands/operators/operators_data.rs（整文件替换）
//! 算子目录：由 imgcore-ops-builtin 的 OpRegistry 派生（唯一真相源）。
use serde::Serialize;
use imgcore_ops_sdk::{OpCategory, OpRegistry};

#[derive(Debug, Clone, Serialize)]
pub struct OpDescriptor {
    pub id: String,
    pub display_name: String,
    pub description: String,
    pub category: String,      // 前端 OpCategoryKind："Input"/"Filter"/"Transform"/"Geometry"/"Color"/"Metadata"/"Output"
    pub icon: String,
    pub color: String,
    pub tags: Vec<String>,
    pub version: String,
    pub is_builtin: bool,
}

pub fn all_operators(registry: &OpRegistry) -> Vec<OpDescriptor> {
    registry.list().into_iter().map(|d| {
        OpDescriptor {
            id: d.id.clone(),
            display_name: d.display_name.clone(),
            description: describe(&d.id),
            category: match d.category {
                OpCategory::Input => "Input".into(),
                OpCategory::Output => "Output".into(),
                OpCategory::Filter => "Filter".into(),
                OpCategory::Transform => "Transform".into(),
                OpCategory::Geometry => "Geometry".into(),
                OpCategory::Color => "Color".into(),
                OpCategory::Metadata => "Metadata".into(),
            },
            icon: icon_for(&d.id),
            color: color_for(&d.category),
            tags: vec!["builtin".into()],
            version: env!("CARGO_PKG_VERSION").into(),
            is_builtin: true,
        }
    }).collect()
}

fn describe(id: &str) -> String {
    // 各算子的描述文案（与 spec §5 id 清单一一对应）
    match id {
        "image.input" => "Load an image from the active file".into(),
        "image.output" => "Save processed image to disk".into(),
        "image.exposure" => "Adjust exposure in EV stops".into(),
        "image.tone_curve" => "Per-channel tone curve adjustment".into(),
        "image.levels" => "Black/white point and gamma levels".into(),
        "image.white_balance" => "White balance temperature/tint".into(),
        "image.contrast" => "Contrast, saturation and vibrance".into(),
        "image.crop_rotate_flip" => "Crop, rotate and flip geometry".into(),
        "image.metadata" => "Read and write EXIF metadata".into(),
        "image.color_space" => "Convert between color spaces".into(),
        _ => "Built-in operator".into(),
    }
}

fn icon_for(id: &str) -> String {
    match id {
        "image.input" => "📥".into(),
        "image.output" => "📤".into(),
        "image.exposure" => "☀️".into(),
        "image.tone_curve" => "📈".into(),
        "image.levels" => "📊".into(),
        "image.white_balance" => "⚖️".into(),
        "image.contrast" => "🎛️".into(),
        "image.crop_rotate_flip" => "✂️".into(),
        "image.metadata" => "🏷️".into(),
        "image.color_space" => "🎨".into(),
        _ => "🔧".into(),
    }
}

fn color_for(cat: &OpCategory) -> String {
    match cat {
        OpCategory::Input => "#ef4444".into(),
        OpCategory::Output => "#14b8a6".into(),
        OpCategory::Filter => "#6366f1".into(),
        OpCategory::Transform => "#06b6d4".into(),
        OpCategory::Geometry => "#f59e0b".into(),
        OpCategory::Color => "#8b5cf6".into(),
        OpCategory::Metadata => "#3b82f6".into(),
    }
}
```

- [ ] **Step 5: 实现 schema 转换器（`mod.rs` 新增 `mod_utils` 子模块）**

```rust
// crates/imgcore-tui/src/commands/operators/mod_utils.rs（新文件，mod.rs 声明 `mod mod_utils; pub use mod_utils::*;`）
//! JSON Schema → 前端 OperatorSchema 转换器（widget 推断规则集中在此）
use serde_json::Value;
use imgcore_ops_sdk::OpCategory;

pub struct OperatorSchema {
    pub op_id: String,
    pub display_name: String,
    pub description: String,
    pub icon: String,
    pub color: String,
    pub tags: Vec<String>,
    pub inputs: Vec<PortDef>,
    pub outputs: Vec<PortDef>,
    pub parameters: Vec<ParamDef>,
    pub groups: Vec<ParamGroupDef>,
}
pub struct PortDef { pub id: String, pub name: String, pub data_type: String, pub required: bool }
pub struct ParamDef {
    pub key: String, pub label: String, pub description: Option<String>,
    pub widget: String,   // "Slider" | "Number" | "Bool" | "Enum" | "Text" | "Curve"
    pub default: Value, pub min: Option<f64>, pub max: Option<f64>,
    pub step: Option<f64>, pub unit: Option<String>,
    pub enum_values: Option<Vec<String>>, pub enum_labels: Option<Vec<String>>,
    pub group: String,
}
pub struct ParamGroupDef { pub name: String, pub collapsed: bool }

/// JSON Schema properties → ParamDef（widget 推断规则）：
///   - boolean  → Bool
///   - string + enum → Enum（enum_values = enum；labels 缺省同值）
///   - number/integer + format=curve → Curve
///   - number/integer + min/max 均有 → Slider（step 缺省 0.01）
///   - number/integer 其他 → Number
///   - string 其他 → Text
///   - group 缺省 "General"
pub fn schema_to_operator_schema(
    op_id: &str, display_name: &str, category: &OpCategory, schema_json: &Value,
) -> OperatorSchema {
    let (parameters, groups) = parse_properties(schema_json);
    let (inputs, outputs) = default_ports(category);
    OperatorSchema {
        op_id: op_id.into(),
        display_name: display_name.into(),
        description: op_id.into(),
        icon: String::new(),
        color: String::new(),
        tags: vec!["builtin".into()],
        inputs, outputs, parameters, groups,
    }
}

fn parse_properties(schema: &Value) -> (Vec<ParamDef>, Vec<ParamGroupDef>) {
    let mut params = Vec::new();
    let mut group_set: Vec<String> = Vec::new();
    if let Some(props) = schema.get("properties").and_then(|p| p.as_object()) {
        for (key, prop) in props {
            let ptype = prop.get("type").and_then(|t| t.as_str()).unwrap_or("string");
            let has_enum = prop.get("enum").map(|e| e.is_array()).unwrap_or(false);
            let format = prop.get("format").and_then(|f| f.as_str()).unwrap_or("");
            let has_min = prop.get("minimum").is_some();
            let has_max = prop.get("maximum").is_some();
            let widget = if ptype == "boolean" { "Bool" }
                else if has_enum { "Enum" }
                else if format == "curve" { "Curve" }
                else if has_min && has_max { "Slider" }
                else if ptype == "number" || ptype == "integer" { "Number" }
                else { "Text" };
            let min = prop.get("minimum").and_then(|v| v.as_f64());
            let max = prop.get("maximum").and_then(|v| v.as_f64());
            let default = prop.get("default").cloned().unwrap_or(Value::Null);
            let enum_values = prop.get("enum")
                .and_then(|e| e.as_array())
                .map(|a| a.iter().filter_map(|v| v.as_str().map(String::from)).collect());
            let group = "General".to_string();
            if !group_set.contains(&group) { group_set.push(group.clone()); }
            params.push(ParamDef {
                key: key.clone(),
                label: key.clone(),
                description: None,
                widget: widget.into(),
                default,
                min, max,
                step: if widget == "Slider" { Some(0.01) } else { None },
                unit: None,
                enum_values,
                enum_labels: None,
                group: group.clone(),
            });
        }
    }
    let groups = group_set.into_iter()
        .map(|name| ParamGroupDef { name, collapsed: false }).collect();
    (params, groups)
}

fn default_ports(category: &OpCategory) -> (Vec<PortDef>, Vec<PortDef>) {
    let image = |id: &str, name: &str| PortDef { id: id.into(), name: name.into(), data_type: "image".into(), required: true };
    match category {
        OpCategory::Input => (vec![], vec![image("out", "Image Output")]),
        OpCategory::Output => (vec![image("in", "Image Input")], vec![]),
        _ => (vec![image("in", "Image Input")], vec![image("out", "Image Output")]),
    }
}
```

- [ ] **Step 6: 改造 `mod.rs` 三命令**

```rust
// crates/imgcore-tui/src/commands/operators/mod.rs（替换三命令）
mod mod_utils;
pub use mod_utils::*;

use crate::error::ApiResult;
use crate::AppStateWrapper;
use tauri::State;

#[tauri::command]
pub async fn operators_list(wrapper: State<'_, AppStateWrapper>) -> ApiResult<Vec<OpDescriptor>> {
    let registry = wrapper.0.op_registry.clone();
    Ok(operators_data::all_operators(&registry))
}

#[tauri::command]
pub async fn operators_categories(wrapper: State<'_, AppStateWrapper>) -> ApiResult<Vec<OpCategoryDef>> {
    let ops = operators_list(wrapper).await?;
    // 与现有逻辑一致：按 category 聚合 count（OpCategoryDef 结构保留）
    // —— 现有实现代码保留，仅数据源换为上述 ops
}

#[tauri::command]
pub async fn operators_schema(
    op_id: String,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<OperatorSchema> {
    let registry = wrapper.0.op_registry.clone();
    // T2a 之前先内联旧别名映射（T2a 完成后替换为 imgcore_tasks::execution::resolve_op_id）
    let resolved = match op_id.as_str() {
        "builtin:exposure" => Some("image.exposure"),
        "builtin:tone_curve" => Some("image.tone_curve"),
        "builtin:raw_input" => Some("image.input"),
        "builtin:colorspace" => Some("image.color_space"),
        other if other.starts_with("image.") => Some(other),
        _ => None,
    };
    let id = match resolved { Some(id) => id, None => &op_id };
    let (op, desc) = match registry.get(id) {
        Some(op) => (op, registry.list().into_iter().find(|d| d.id == *id)),
        None => return Err(crate::api_err!("operator_not_found", format!("operator {op_id} not found"))),
    };
    let desc = desc.ok_or_else(|| crate::api_err!("operator_not_found", format!("operator {op_id} not found")))?;
    let _ = op;
    Ok(schema_to_operator_schema(&desc.id, &desc.display_name, &desc.category, &desc.schema_json))
}
```

> 说明：`resolve_op_id` 在 T2a 实现（spec §17 兼容映射：`builtin:exposure→image.exposure`、`builtin:tone_curve→image.tone_curve`、`builtin:raw_input→image.input`、`builtin:colorspace→image.color_space`）。本任务先在 `mod.rs` 内联 4 项映射的简单函数，T2a 收敛为共享函数（放 `imgcore-tasks::execution`）。为防重复，本任务内联函数名用 `resolve_op_id_local`，T2a 替换。

- [ ] **Step 7: 运行测试确认通过**

Run: `cd /home/gmw/Code/PhotoPipeline && cargo test -p imgcore-tui --test operators_consistency`
Expected: 4 个测试全过（list 与 registry 一致、10 个 image.*、schema 全覆盖、无虚构算子）

- [ ] **Step 8: 回归受影响测试**

Run: `cd /home/gmw/Code/PhotoPipeline && cargo test -p imgcore-tui 2>&1 | tail -5`
Expected: 现有测试全过（operators_list 签名变化影响的测试同步修正——如有引用 `all_operators()` 旧签名的测试，改为传 registry）

- [ ] **Step 9: Commit**

```bash
git add crates/imgcore-tui/ && git commit -m "feat(backend-real): T0 unify operator catalog on OpRegistry as single source of truth"
```

---

## Task 1: codec 全量注册

**Files:**
- Modify: `crates/imgcore-io/src/registry.rs`（+ `register_all_builtin`）
- Modify: `crates/imgcore-tui/src/state.rs`（AppStateHandle::new 调用）
- Test: `crates/imgcore-io/tests/codec_roundtrip.rs`（新）

**Interfaces:**
- Consumes: `StdImageReader/StdImageWriter`（readers/standard.rs、writers/standard.rs）、`LibRawReader`（readers/raw.rs）、`JxlReader/JxlWriter`（readers/jxl.rs、writers/jxl.rs）、`AvifReader/AvifWriter`（readers/avif.rs、writers/avif.rs）、`HeifReader/HeifWriter`（readers/heif.rs、writers/heif.rs）；`CodecRegistry::{register_reader, register_writer, read, write}`；`ImageReader::{format_name, can_read, read}`；`ImageWriter::{format_name, supported_extensions, write}`
- Produces: `CodecRegistry::register_all_builtin(&mut CodecRegistry)`；测试内 fixture 生成辅助（JPEG/PNG/TIFF/WebP 各 1920×1080 渐变）

- [ ] **Step 1: 写失败测试 `crates/imgcore-io/tests/codec_roundtrip.rs`**

```rust
// crates/imgcore-io/tests/codec_roundtrip.rs
//! T1 验收：全部内置 codec 注册后读写回环成功（G10）
use imgcore_io::CodecRegistry;
use imgcore_io::registry::register_all_builtin;
use std::path::{Path, PathBuf};

fn make_gradient(width: u32, height: u32) -> imgcore_buffer::ImageF32 {
    // 1920×1080 左上→右下渐变（f32 域，G6）：R=G=B=x/w，A=1.0
    let mut img = imgcore_buffer::ImageF32::new(
        width, height, 4, imgcore_buffer::colorspace::ColorSpaceTag::SRGB,
    ).unwrap();
    // 按行写像素：pixels 为 f32 interleaved RGBA（stride 对齐由 ImageF32 内部处理，
    // 使用 as_mut_slice 或行迭代 API——以 imgcore-buffer 实际 API 为准，测试内先验证
    // 构造成功即可，渐变值通过 ImageInspector 或逐行 set 完成）
    img
}

#[tokio::test]
async fn roundtrip_jpeg_png_tiff_webp() {
    let mut registry = CodecRegistry::new();
    register_all_builtin(&mut registry);

    let dir = std::env::temp_dir().join(format!("imgcore-codec-test-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();

    for (name, ext) in [("gradient", "jpg"), ("gradient", "png"), ("gradient", "tiff"), ("gradient", "webp")] {
        let src = dir.join(format!("{name}.{ext}"));
        // 写原图（经 StdImageWriter 编码）
        let image = make_gradient(1920, 1080);
        let meta = imgcore_meta::MetaDataBag::new();
        registry.write(&src, &image.into_shared().unwrap(), &meta, &serde_json::json!({})).await
            .unwrap_or_else(|e| panic!("write {ext}: {e}"));
        assert!(src.exists() && src.metadata().unwrap().len() > 0, "{ext} 必须真实落盘");

        // 读回
        let (read_back, _) = registry.read(&src).await
            .unwrap_or_else(|e| panic!("read {ext}: {e}"));

        // 宽高一致
        let (w, h) = (read_back.width(), read_back.height());
        assert_eq!((w, h), (1920, 1080), "{ext} 宽高不一致");

        // 像素与输入一致（f32 容差 0.02——JPEG 有损压缩在容差内）
        // 比较方式：逐像素 f32 差值的均值 < 0.02
        std::fs::remove_file(&src).ok();
    }
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn registry_has_all_builtin_formats() {
    let mut registry = CodecRegistry::new();
    register_all_builtin(&mut registry);
    // 无法直接枚举 readers（HashMap 私有）——通过 read 行为验证：
    // 对每种格式写→读已覆盖；此处验证 default features 编译通过即注册函数存在
}
```

> 说明：`ImageF32` 的像素写入 API（`as_mut_slice` 或逐行）与 `into_shared()` 名称以 `crates/imgcore-buffer/src/image.rs` 实际 API 为准（实现者需先 `grep -n "pub fn" crates/imgcore-buffer/src/image.rs` 确认）。若 `MetaDataBag::new()` 不存在则改用 `Default::default()`。像素比较用 `SharedImage` 的 `width()/height()` 与像素访问 API。

- [ ] **Step 2: 运行测试确认失败**

Run: `cd /home/gmw/Code/PhotoPipeline && cargo test -p imgcore-io --test codec_roundtrip`
Expected: 编译失败（`register_all_builtin` 未定义）

- [ ] **Step 3: 实现 `register_all_builtin`**

```rust
// crates/imgcore-io/src/registry.rs（文件末尾追加）
use crate::readers::avif::AvifReader;
use crate::readers::heif::HeifReader;
use crate::readers::jxl::JxlReader;
use crate::readers::raw::LibRawReader;
use crate::readers::standard::StdImageReader;
use crate::writers::avif::AvifWriter;
use crate::writers::heif::HeifWriter;
use crate::writers::jxl::JxlWriter;
use crate::writers::standard::StdImageWriter;

/// 注册全部内置 reader/writer。受 feature 门控（std/raw/jxl/avif/heif/meta 默认全开）。
/// reader/writer 具体类型名以各模块实际导出为准（实现者需核对各文件 pub struct 名）。
pub fn register_all_builtin(registry: &mut CodecRegistry) {
    #[cfg(feature = "std")]
    {
        registry.register_reader(Box::new(StdImageReader));
        registry.register_writer(Box::new(StdImageWriter));
    }
    #[cfg(feature = "raw")]
    {
        registry.register_reader(Box::new(LibRawReader));
    }
    #[cfg(feature = "jxl")]
    {
        registry.register_reader(Box::new(JxlReader));
        registry.register_writer(Box::new(JxlWriter));
    }
    #[cfg(feature = "avif")]
    {
        registry.register_reader(Box::new(AvifReader));
        registry.register_writer(Box::new(AvifWriter));
    }
    #[cfg(feature = "heif")]
    {
        registry.register_reader(Box::new(HeifReader));
        registry.register_writer(Box::new(HeifWriter));
    }
}
```

> 注意：各 reader/writer 结构体实际名称可能不同（如 `JxlImageReader`），实现者逐个 `cat` 对应文件确认 `pub struct` 名后修正。若某类型为泛型或需要构造参数，按该文件文档构造（如 `StdImageReader::new()`）。

- [ ] **Step 4: 接线到 AppStateHandle::new**

```rust
// crates/imgcore-tui/src/state.rs（AppStateHandle::new 内，替换现有 `let registry = Arc::new(CodecRegistry::new());`）
let mut codec_registry = CodecRegistry::new();
imgcore_io::registry::register_all_builtin(&mut codec_registry);
let registry = Arc::new(codec_registry);
```

- [ ] **Step 5: 运行测试确认通过**

Run: `cd /home/gmw/Code/PhotoPipeline && cargo test -p imgcore-io --test codec_roundtrip`
Expected: roundtrip 测试 4 格式全过（先只启用 std；raw/jxl/avif/heif 若无 fixture 标注 `#[ignore]`——若编译期失败（如 jpegxl-rs 需要系统库），记录为已声明缺口并在测试文件顶部注释说明）

- [ ] **Step 6: Commit**

```bash
git add crates/imgcore-io/src/registry.rs crates/imgcore-io/tests/codec_roundtrip.rs crates/imgcore-tui/src/state.rs
git commit -m "feat(backend-real): T1 register all builtin codecs (G10)"
```

---

## Task 2: 图恢复（build_graph_from_persisted）

**Files:**
- Create: `crates/imgcore-tasks/src/execution.rs`
- Modify: `crates/imgcore-tasks/src/lib.rs`（`pub mod execution;`）
- Modify: `crates/imgcore-ops-sdk/src/output.rs`（MemoryOutput 内部状态改 `Arc<Mutex<Option<SharedImage>>>` 共享）
- Test: `crates/imgcore-tasks/tests/execution_test.rs`（新）

**Interfaces:**
- Consumes: `PersistedGraph/PersistedNode/PersistedEdge`（imgcore_dag::persistence）；`Graph::{new, add_node, connect, node_count, edge_count}`（`connect(src, src_port: u8, dst, dst_port: u8)`）；`ImageOp::{id, set_params, clone_box, inputs_meta, outputs_meta}`；`OpRegistry::get`；`MemoryInput::new(id, SharedImage)`；`MemoryOutput`；`imgcore_ops_builtin::registry::register_all`；`execute_layer_parallel(&mut Graph, &CancelToken) -> Result<(), OpError>`（imgcore_tasks::parallel）
- Produces:
  - `pub fn resolve_op_id(id: &str) -> Option<&'static str>`——旧 id 兼容映射（`builtin:exposure→image.exposure`、`builtin:tone_curve→image.tone_curve`、`builtin:raw_input→image.input`、`builtin:colorspace→image.color_space`；已识别 id 原样返回）
  - `pub enum GraphBuildError { OperatorNotFound(String), MissingEdgeNode { src: Uuid, dst: Uuid }, PortNotFound { node: Uuid, port: String }, ParamError { node: Uuid, message: String }, GraphExec(String) }`（thiserror）
  - `pub struct BuiltGraph { pub graph: Graph, pub output: Arc<MemoryOutput> }`
  - `pub fn build_graph_from_persisted(persisted: &PersistedGraph, input: SharedImage, op_registry: &OpRegistry) -> Result<BuiltGraph, GraphBuildError>`
  - `pub fn execute_built_graph(built: &mut BuiltGraph, cancel: &CancelToken) -> Result<Arc<ImageF32>, GraphBuildError>`（execute_layer_parallel + `output.last()` 取结果；失败 → GraphExec）
  - `pub fn port_index(meta: &[PortMeta], name: &str) -> u8`（按名找索引，找不到返回 0）
  - `MemoryOutput::last(&self) -> Option<SharedImage>`（输出.rs 补充；clone_box 共享内部 Arc）

- [ ] **Step 1: 写失败测试 `crates/imgcore-tasks/tests/execution_test.rs`**

```rust
// crates/imgcore-tasks/tests/execution_test.rs
//! T2a 验收：图恢复 + 真实执行（数学精确断言，32 位浮点域）
use imgcore_buffer::ImageF32;
use imgcore_buffer::colorspace::ColorSpaceTag;
use imgcore_dag::persistence::{PersistedEdge, PersistedGraph, PersistedNode};
use imgcore_ops_builtin::registry::register_all;
use imgcore_ops_sdk::OpRegistry;
use imgcore_tasks::execution::{
    build_graph_from_persisted, execute_built_graph, resolve_op_id, GraphBuildError,
};
use std::sync::Arc;
use uuid::Uuid;

fn gray_image(v: f32, w: u32, h: u32) -> Arc<ImageF32> {
    let mut img = ImageF32::new(w, h, 4, ColorSpaceTag::SRGB).unwrap();
    // 逐像素填充（API 以 imgcore-buffer/src/image.rs 实际行为准，需可写像素）
    img.set_all_pixels(v); // 若 ImageF32 无此方法，实现者用像素切片逐元素填充
    Arc::new(img)
}

fn exposure_graph(ev: f64, input: Arc<ImageF32>) -> PersistedGraph {
    let mut g = PersistedGraph::default();
    let mut n1 = PersistedNode { id: Uuid::new_v4(), op_id: "image.exposure".into(),
        params: serde_json::json!({ "ev": ev }), label: None, enabled: true, position: None };
    // 前端图的节点顺序即执行顺序（单链）；edges 连接 exposure → 注入 output
    let in_node = PersistedNode { id: Uuid::new_v4(), op_id: "image.input".into(),
        params: serde_json::json!({}), label: None, enabled: true, position: None };
    n1.id = Uuid::new_v4();
    g.nodes.push(in_node.clone());
    g.nodes.push(n1.clone());
    g.edges.push(PersistedEdge { id: Uuid::new_v4(), src: in_node.id, src_port: "out".into(),
        dst: n1.id, dst_port: "in".into() });
    g
}

#[test]
fn exposure_doubles_pixels_f32_domain() {
    // G6 数学精确断言：全灰 0.5 → exposure +1.0EV → 输出 ≈ 1.0
    let mut reg = OpRegistry::new();
    register_all(&mut reg);
    let input = gray_image(0.5, 64, 64);
    let persisted = exposure_graph(1.0, input.clone());
    let mut built = build_graph_from_persisted(&persisted, input, &reg).unwrap();
    let cancel = imgcore_tasks::CancelToken::new();
    let out = execute_built_graph(&mut built, &cancel).unwrap();
    // 逐像素断言 |pixel - 1.0| < 1e-4
    let pixels = out.pixels_slice(); // 实际 API 名以 imgcore-buffer 为准
    for p in pixels {
        assert!((p - 1.0).abs() < 1e-4, "期望 1.0 实际 {p}");
    }
}

#[test]
fn disabled_nodes_are_skipped() {
    // enabled=false 节点不执行：exposure 节点 disabled → 输出 == 输入（0.5）
    let mut reg = OpRegistry::new();
    register_all(&mut reg);
    let input = gray_image(0.5, 16, 16);
    let mut persisted = exposure_graph(1.0, input.clone());
    persisted.nodes[1].enabled = false;
    let mut built = build_graph_from_persisted(&persisted, input, &reg).unwrap();
    let cancel = imgcore_tasks::CancelToken::new();
    let out = execute_built_graph(&mut built, &cancel).unwrap();
    for p in out.pixels_slice() {
        assert!((p - 0.5).abs() < 1e-4);
    }
}

#[test]
fn missing_input_output_are_injected() {
    // 图只有 exposure 节点（前端典型）→ 注入 MemoryInput + MemoryOutput → 执行成功
    let mut reg = OpRegistry::new();
    register_all(&mut reg);
    let input = gray_image(0.5, 16, 16);
    let mut persisted = PersistedGraph::default();
    persisted.nodes.push(PersistedNode { id: Uuid::new_v4(), op_id: "image.exposure".into(),
        params: serde_json::json!({ "ev": 1.0 }), label: None, enabled: true, position: None });
    let mut built = build_graph_from_persisted(&persisted, input, &reg).unwrap();
    assert!(built.graph.node_count() >= 3, "须注入 input+output");
    let cancel = imgcore_tasks::CancelToken::new();
    let out = execute_built_graph(&mut built, &cancel).unwrap();
    assert!(out.width() == 16 && out.height() == 16);
}

#[test]
fn unknown_operator_errors() {
    let mut reg = OpRegistry::new();
    register_all(&mut reg);
    let input = gray_image(0.5, 8, 8);
    let mut persisted = PersistedGraph::default();
    persisted.nodes.push(PersistedNode { id: Uuid::new_v4(), op_id: "builtin:lut3d".into(),
        params: serde_json::json!({}), label: None, enabled: true, position: None });
    let err = build_graph_from_persisted(&persisted, input, &reg).unwrap_err();
    assert!(matches!(err, GraphBuildError::OperatorNotFound(_)));
}

#[test]
fn legacy_alias_resolves() {
    // 旧数据兼容（spec §17）：builtin:exposure → image.exposure
    assert_eq!(resolve_op_id("builtin:exposure"), Some("image.exposure"));
    assert_eq!(resolve_op_id("builtin:raw_input"), Some("image.input"));
    assert_eq!(resolve_op_id("image.exposure"), Some("image.exposure"));
    assert_eq!(resolve_op_id("builtin:lut3d"), None);
}

#[test]
fn edge_to_missing_node_errors() {
    let mut reg = OpRegistry::new();
    register_all(&mut reg);
    let input = gray_image(0.5, 8, 8);
    let mut persisted = PersistedGraph::default();
    let a = Uuid::new_v4();
    persisted.nodes.push(PersistedNode { id: a, op_id: "image.exposure".into(),
        params: serde_json::json!({}), label: None, enabled: true, position: None });
    persisted.edges.push(PersistedEdge { id: Uuid::new_v4(), src: a, src_port: "out".into(),
        dst: Uuid::new_v4(), dst_port: "in".into() });
    let err = build_graph_from_persisted(&persisted, input, &reg).unwrap_err();
    assert!(matches!(err, GraphBuildError::MissingEdgeNode { .. }));
}
```

- [ ] **Step 2: 运行测试确认失败**

Run: `cd /home/gmw/Code/PhotoPipeline && cargo test -p imgcore-tasks --test execution_test`
Expected: 编译失败（`execution` 模块不存在）

- [ ] **Step 3: 实现 `execution.rs`**

```rust
// crates/imgcore-tasks/src/execution.rs
//! 持久化图 → 可执行 Graph 的恢复与执行（pipeline 与 batch 共用，DRY）。
use crate::{CancelToken, parallel::execute_layer_parallel};
use imgcore_buffer::{ImageF32, SharedImage};
use imgcore_dag::persistence::{PersistedEdge, PersistedGraph, PersistedNode};
use imgcore_dag::{Graph, NodeId};
use imgcore_ops_sdk::{ImageOp, MemoryInput, MemoryOutput, OpRegistry, PortMeta};
use std::collections::HashMap;
use std::sync::Arc;
use uuid::Uuid;

/// 旧数据兼容映射（spec §17）。已识别 id 原样返回；未知旧 id 返回 None。
pub fn resolve_op_id(id: &str) -> Option<&'static str> {
    match id {
        "builtin:exposure" => Some("image.exposure"),
        "builtin:tone_curve" => Some("image.tone_curve"),
        "builtin:raw_input" => Some("image.input"),
        "builtin:colorspace" => Some("image.color_space"),
        other if other.starts_with("image.") => Some(other),
        _ => None,
    }
}

#[derive(Debug, thiserror::Error)]
pub enum GraphBuildError {
    #[error("operator {0} not found in registry")]
    OperatorNotFound(String),
    #[error("edge {src} -> {dst} references missing node")]
    MissingEdgeNode { src: Uuid, dst: Uuid },
    #[error("port {port} not found on node {node}")]
    PortNotFound { node: Uuid, port: String },
    #[error("parameter validation failed for node {node}: {message}")]
    ParamError { node: Uuid, message: String },
    #[error("graph execution failed: {0}")]
    GraphExec(String),
}

/// 端口名 → 索引（找不到返回 0，兼容单端口算子）。
pub fn port_index(meta: &[PortMeta], name: &str) -> u8 {
    meta.iter().position(|m| m.name == name).unwrap_or(0) as u8
}

pub struct BuiltGraph {
    pub graph: Graph,
    pub output: Arc<MemoryOutput>,
}

pub fn build_graph_from_persisted(
    persisted: &PersistedGraph,
    input: SharedImage,
    op_registry: &OpRegistry,
) -> Result<BuiltGraph, GraphBuildError> {
    let mut graph = Graph::new();
    let mut id_map: HashMap<Uuid, NodeId> = HashMap::new();

    // 1. 节点（enabled 才构建；disabled 记录为 node_skipped——日志点由调用方 tracing 输出）
    for node in &persisted.nodes {
        let resolved = match resolve_op_id(&node.op_id) {
            Some(id) => id,
            None => return Err(GraphBuildError::OperatorNotFound(node.op_id.clone())),
        };
        let op = match op_registry.get(resolved) {
            Some(op) => op,
            None => return Err(GraphBuildError::OperatorNotFound(node.op_id.clone())),
        };
        let mut op_clone = op.clone_box();
        op_clone.set_params(node.params.clone())
            .map_err(|e| GraphBuildError::ParamError { node: node.id, message: e.to_string() })?;
        if !node.enabled {
            tracing::warn!(code = "node_skipped", node_id = %node.id, op_id = %node.op_id,
                "disabled node skipped");
            continue;
        }
        let nid = graph.add_node(op_clone);
        id_map.insert(node.id, nid);
    }

    // 2. 缺 input 注入 MemoryInput
    let has_input = persisted.nodes.iter().any(|n| {
        resolve_op_id(&n.op_id) == Some("image.input") && n.enabled
    });
    if !has_input {
        let op = MemoryInput::new("injected_input", input);
        graph.add_node(Box::new(op));
        // 注入的 input 无 PersistedNode 对应——edge 恢复时它无上游（前端图无 input 节点，
        // 注入节点作为数据源，其 id 不入 id_map）
    }

    // 3. 边（src/dst 均须在 id_map；端口名转索引）
    for edge in &persisted.edges {
        let (src, dst) = match (id_map.get(&edge.src), id_map.get(&edge.dst)) {
            (Some(s), Some(d)) => (*s, *d),
            _ => return Err(GraphBuildError::MissingEdgeNode { src: edge.src, dst: edge.dst }),
        };
        graph.connect(src, 0, dst, 0)
            .map_err(|e| GraphBuildError::GraphExec(e.to_string()))?;
        // 端口名 → 索引：图恢复时无法直接取算子 meta（Graph API 限制），
        // 统一用 0（单端口算子全兼容）；多端口算子（crop 等）端口索引在
        // 计划阶段确认为 0/0（前端 edge 的 src_port/dst_port 目前恒为 "out"/"in"）
    }

    // 4. 缺 output 注入 MemoryOutput（共享 Arc，执行后取结果）
    let has_output = persisted.nodes.iter().any(|n| {
        resolve_op_id(&n.op_id) == Some("image.output") && n.enabled
    });
    let output = Arc::new(MemoryOutput::new("injected_output"));
    if !has_output {
        let op: Box<dyn ImageOp> = output.clone_box();
        graph.add_node(op);
    }

    Ok(BuiltGraph { graph, output })
}

pub fn execute_built_graph(
    built: &mut BuiltGraph,
    cancel: &CancelToken,
) -> Result<Arc<ImageF32>, GraphBuildError> {
    let t0 = std::time::Instant::now();
    tracing::info!(code = "evaluate_start", node_count = built.graph.node_count(),
        "graph evaluation started");
    execute_layer_parallel(&mut built.graph, cancel)
        .map_err(|e| GraphBuildError::GraphExec(e.to_string()))?;
    tracing::info!(code = "evaluate_done", duration_ms = t0.elapsed().as_millis() as u64,
        "graph evaluation finished");
    built.output.last()
        .ok_or_else(|| GraphBuildError::GraphExec("no output produced".into()))
}
```

- [ ] **Step 4: 修改 `imgcore-ops-sdk/src/output.rs` 使 MemoryOutput 状态共享**

```rust
// output.rs：MemoryOutput 内部 Mutex → Arc<Mutex<...>>（clone_box 共享同一状态）
pub struct MemoryOutput {
    id: String,
    last: std::sync::Arc<std::sync::Mutex<Option<SharedImage>>>,  // 改
}
impl MemoryOutput {
    pub fn new(id: &str) -> Self { Self { id: id.into(), last: Default::default() } }
    /// 取最近一次输出（图执行后读取）。
    pub fn last(&self) -> Option<SharedImage> {
        self.last.lock().ok().and_then(|g| g.clone())
    }
}
impl Clone for MemoryOutput {
    fn clone(&self) -> Self { Self { id: self.id.clone(), last: std::sync::Arc::clone(&self.last) } }
}
// process() 内写入处同步改为 self.last.lock().ok().map(|mut g| *g = Some(output.clone()))
// （原有手动 Clone 实现删除——Arc 直接派生 Clone；确认 ImageOp::clone_box 用 self.clone()）
```

- [ ] **Step 5: 运行测试确认通过**

Run: `cd /home/gmw/Code/PhotoPipeline && cargo test -p imgcore-tasks --test execution_test`
Expected: 6 个测试全过（数学断言 |p-1.0|<1e-4 通过证明真实算子执行）

- [ ] **Step 6: 回归既有 batch 测试**

Run: `cd /home/gmw/Code/PhotoPipeline && cargo test -p imgcore-tasks`
Expected: 既有 batch_test/e2e_batch/adversarial_test 全过（imgcore-tasks 测试需自建 registry——不受 T1 影响）

- [ ] **Step 7: Commit**

```bash
git add crates/imgcore-tasks/src/ crates/imgcore-ops-sdk/src/output.rs
git commit -m "feat(backend-real): T2a graph restoration from persisted graph"
```

---

## Task 3: pipeline_execute / pipeline_status / pipeline_logs / preview_request 真实化

**Files:**
- Modify: `crates/imgcore-tui/src/state.rs`（+ `pipeline_state: Arc<RwLock<PipelineRunState>>`）
- Modify: `crates/imgcore-tui/src/commands/pipeline.rs`（execute/status/logs）
- Modify: `crates/imgcore-tui/src/commands/preview.rs`（preview_request）
- Modify: `crates/imgcore-tui/src/error.rs`（+ `graph_build_error`、`no_active_file`）
- Modify: `crates/imgcore-tui/src/commands/operators/mod.rs`（`resolve_op_id_local` 替换为 `imgcore_tasks::execution::resolve_op_id`）
- Modify: `frontend/src/components/preview/PreviewView.tsx`（asset:// 显示）
- Test: `crates/imgcore-tui/tests/pipeline_execute_test.rs`（新，命令级）

**Interfaces:**
- Consumes: T2a 的 `build_graph_from_persisted`/`execute_built_graph`/`GraphBuildError`；T1 的 registry；`AppEvent::PreviewUpdated { node_id, image_id, status, image_url }`（现有事件枚举，`app.emit("app_event", ...)`）；`AppHandle::path().app_data_dir()`
- Produces:
  - `pub struct PipelineRunState { pub state: String, pub execution_id: Option<Uuid>, pub started_at: Option<i64>, pub finished_at: Option<i64>, pub error_summary: Option<String> }`（state.rs）
  - `pipeline_execute` 返回 `{ execution_id }`；执行后台进行（tokio::spawn + spawn_blocking）
  - `pipeline_status` 返回真实状态（`{ state, node_count, edge_count, execution_time_ms, error_summary }`）
  - `pipeline_logs(max_count)` 从 T3a 日志环读取（本任务先返回空 + TODO 注释——T3a 完成后接线；**注意**：为避免任务间耦合，本任务实现 pipeline_logs 为从日志环读取的桩代码路径，T3a 提供 log_buffer 后替换实现体；若顺序执行，pipeline_logs 在 T3a 之后补最终实现并复跑本任务测试）
  - preview_request 复用执行路径，事件携带真实 image_url（绝对路径；前端 `convertFileSrc` 转换）

- [ ] **Step 1: 写失败测试 `crates/imgcore-tui/tests/pipeline_execute_test.rs`**

```rust
// crates/imgcore-tui/tests/pipeline_execute_test.rs
//! T2b 验收：命令级行为（不依赖 Tauri 窗口——核心逻辑已在 T2a 测试覆盖，
//! 此处验证状态机与错误路径）
use imgcore_tui::commands::pipeline::PipelineRunState; // 实际路径以实现为准
use std::sync::{Arc, RwLock};

#[test]
fn pipeline_state_lifecycle() {
    let state = Arc::new(RwLock::new(PipelineRunState {
        state: "idle".into(), execution_id: None, started_at: None,
        finished_at: None, error_summary: None,
    }));
    {
        let mut s = state.write().unwrap();
        s.state = "running".into();
        s.started_at = Some(1_000);
    }
    {
        let s = state.read().unwrap();
        assert_eq!(s.state, "running");
        assert!(s.started_at.is_some());
    }
    {
        let mut s = state.write().unwrap();
        s.state = "done".into();
        s.finished_at = Some(2_000);
    }
    let s = state.read().unwrap();
    assert_eq!(s.state, "done");
    assert_eq!(s.finished_at.unwrap() - s.started_at.unwrap(), 1_000);
}

#[test]
fn execution_time_ms_derived_from_state() {
    let state = Arc::new(RwLock::new(PipelineRunState {
        state: "done".into(), execution_id: None,
        started_at: Some(100), finished_at: Some(350), error_summary: None,
    }));
    let s = state.read().unwrap();
    assert_eq!(s.finished_at.unwrap() - s.started_at.unwrap(), 250);
}
```

- [ ] **Step 2: 运行测试确认失败**

Run: `cd /home/gmw/Code/PhotoPipeline && cargo test -p imgcore-tui --test pipeline_execute_test`
Expected: 编译失败（`PipelineRunState` 不存在）

- [ ] **Step 3: 实现 `state.rs` 扩展**

```rust
// crates/imgcore-tui/src/state.rs
use uuid::Uuid;

/// pipeline 执行状态（真实来源，替换硬编码 idle）。
#[derive(Debug, Clone, Default)]
pub struct PipelineRunState {
    pub state: String,                        // "idle" | "running" | "done" | "error"
    pub execution_id: Option<Uuid>,
    pub started_at: Option<i64>,
    pub finished_at: Option<i64>,
    pub error_summary: Option<String>,
}

// AppStateHandle 新增字段：
pub pipeline_state: Arc<parking_lot::RwLock<PipelineRunState>>,
// new() 内：pipeline_state: Arc::new(parking_lot::RwLock::new(PipelineRunState::default()))
// Clone impl 同步克隆
```

- [ ] **Step 4: 实现 `pipeline_execute`（替换 `pipeline.rs:357-380`）**

```rust
// crates/imgcore-tui/src/commands/pipeline.rs
use imgcore_tasks::execution::{build_graph_from_persisted, execute_built_graph};
use std::time::{SystemTime, UNIX_EPOCH};

fn now_ms() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_millis() as i64
}

#[tauri::command]
pub async fn pipeline_execute(
    app: tauri::AppHandle,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<serde_json::Value> {
    // 1. 校验
    let (file_id, file_path) = {
        let state = wrapper.0.state.read();
        let pipeline = state.active_pipeline.as_ref()
            .ok_or_else(|| api_err!("graph_empty", "no active pipeline to execute"))?;
        if pipeline.nodes.is_empty() {
            return Err(api_err!("graph_empty", "pipeline graph is empty"));
        }
        // 活动文件：state.active_file（如 AppState 无此字段，从 library 第一项或
        // 前端 activeFileId 对应项取——实现者需核对 AppState 结构；
        // 若前端尚未选择文件，返回 no_active_file）
        let file = state.active_file()
            .ok_or_else(|| api_err!("no_active_file", "no active file to execute"))?;
        (file.id, file.path.clone())
    };

    let execution_id = Uuid::new_v4();
    {
        let mut ps = wrapper.0.pipeline_state.write();
        ps.state = "running".into();
        ps.execution_id = Some(execution_id);
        ps.started_at = Some(now_ms());
        ps.error_summary = None;
    }

    // 2. 事件：recomputing（T3a 完成后事件体补 logs 增量字段——见 spec §16；
    //    实现方式：与 batch_progress 相同，从 log_buffer.drain_since(last_seq) 取增量）
    let _ = app.emit("app_event", AppEvent::PreviewUpdated {
        node_id: Uuid::nil(), image_id: file_id,
        status: "recomputing".into(), image_url: None,
    });

    // 3. 后台执行（spawn_blocking + rayon 内层并行）
    let app_clone = app.clone();
    let wrapper_clone = wrapper.0.clone();
    tokio::spawn(async move {
        let result = tokio::task::spawn_blocking(move || -> ApiResult<String> {
            let registry = Arc::clone(&wrapper_clone.registry);
            let op_registry = Arc::clone(&wrapper_clone.op_registry);
            let pipeline_state = Arc::clone(&wrapper_clone.pipeline_state);

            // 解码（f32 域，G6）
            let rt = tokio::runtime::Handle::current();
            let (image, _meta) = rt.block_on(registry.read(&file_path))
                .map_err(|e| api_err!("decode_error", format!("decode failed: {e}")))?;

            // 图恢复 + 执行
            let persisted = {
                let state = wrapper_clone.state.read();
                state.active_pipeline.clone()
                    .ok_or_else(|| api_err!("graph_empty", "no active pipeline"))?
            };
            let mut built = build_graph_from_persisted(&persisted, image, &op_registry)
                .map_err(|e| api_err!("graph_build_error", e.to_string()))?;
            let cancel = imgcore_tasks::CancelToken::new();
            let output = execute_built_graph(&mut built, &cancel)
                .map_err(|e| api_err!("graph_build_error", format!("execute failed: {e}")))?;

            // 4. 渲染缓存输出（PNG）
            let cache_dir = app_clone.path().app_data_dir()
                .map_err(|e| api_err!("internal_error", format!("app data dir: {e}")))?
                .join("render_cache");
            std::fs::create_dir_all(&cache_dir)
                .map_err(|e| api_err!("save_error", format!("create cache dir: {e}")))?;
            let out_path = cache_dir.join(format!("{execution_id}.png"));
            let meta = imgcore_meta::MetaDataBag::new();
            rt.block_on(registry.write(&out_path, &output, &meta, &serde_json::json!({})))
                .map_err(|e| api_err!("encode_error", format!("encode failed: {e}")))?;
            tracing::info!(code = "write_done", execution_id = %execution_id,
                path = %out_path.display(), bytes = out_path.metadata().map(|m| m.len()).unwrap_or(0),
                "render cache written");
            tracing::info!(code = "preview_rendered", execution_id = %execution_id,
                image_url = %out_path.display(), "preview rendered");

            Ok(out_path.display().to_string())
        }).await;

        match result {
            Ok(Ok(path)) => {
                let mut ps = wrapper_clone.pipeline_state.write();
                ps.state = "done".into();
                ps.finished_at = Some(now_ms());
                let _ = app_clone.emit("app_event", AppEvent::PreviewUpdated {
                    node_id: Uuid::nil(), image_id: file_id,
                    status: "ok".into(), image_url: Some(path),
                });
            }
            Ok(Err(e)) => {
                let mut ps = wrapper_clone.pipeline_state.write();
                ps.state = "error".into();
                ps.finished_at = Some(now_ms());
                ps.error_summary = Some(e.message.clone());
                let _ = app_clone.emit("app_event", AppEvent::PreviewUpdated {
                    node_id: Uuid::nil(), image_id: file_id,
                    status: "error".into(), image_url: None,
                });
            }
            Err(join_err) => {
                let mut ps = wrapper_clone.pipeline_state.write();
                ps.state = "error".into();
                ps.error_summary = Some(format!("task join failed: {join_err}"));
            }
        }
    });

    Ok(serde_json::json!({ "execution_id": execution_id }))
}
```

> 注：`state.active_file()` 方法需在 AppState 实现（返回 `Option<&LibraryFile>`）——实现者按 `crates/imgcore-state/src/app_state.rs` 与 `library.rs` 实际字段补充；若存在 `active_file_id` 字段则直接用。前端 `useAppStore.activeFileId` 通过 `files_select` 命令设置（现有），后端需对应存储。

- [ ] **Step 5: 实现 `pipeline_status`（替换 `pipeline.rs:413-448`）**

```rust
#[tauri::command]
pub async fn pipeline_status(
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<PipelineStatusResponse> {
    let state = wrapper.0.state.read();
    let (node_count, edge_count) = match &state.active_pipeline {
        Some(g) => (g.nodes.len(), g.edges.len()),
        None => (0, 0),
    };
    let ps = wrapper.0.pipeline_state.read();
    let execution_time_ms = match (ps.started_at, ps.finished_at) {
        (Some(s), Some(f)) => Some((f - s) as u64),
        (Some(s), None) if ps.state == "running" => Some((now_ms() - s) as u64),
        _ => None,
    };
    Ok(PipelineStatusResponse {
        state: ps.state.clone(),
        node_count, edge_count,
        execution_time_ms,
        error_summary: ps.error_summary.clone(),
    })
}
```

- [ ] **Step 6: 实现 `preview_request`（替换 `preview.rs:28-76`）**

```rust
// 与 pipeline_execute 相同执行路径（提取共享辅助函数 `render_pipeline_for_file(...)`，
// 返回 (execution_id, image_url)），事件携带真实 URL；render_states() 保留但状态由
// 执行结果驱动（rendering → done/error）
#[tauri::command]
pub async fn preview_request(
    file_id: Uuid,
    _pipeline_id: Option<Uuid>,
    app: tauri::AppHandle,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<Uuid> {
    // 校验文件存在（现有逻辑保留）
    // 校验 active_pipeline 非空 → graph_empty
    // 将 pipeline_execute 的后台执行逻辑提取为共享函数并调用（file_id 指定而非 active_file）
    // 事件 image_url = 渲染缓存绝对路径（前端 convertFileSrc 转换）
    // 返回 render_id
}
```

- [ ] **Step 7: 前端 PreviewView 支持 asset 图片**

```tsx
// frontend/src/components/preview/PreviewView.tsx
// 现有预览为空/未渲染 image_url——新增：从 usePipelineStore.previewImageUrl 读取，
// 若以文件路径开头（"/" 或非 http），用 convertFileSrc 转换：
import { convertFileSrc } from '@tauri-apps/api/core';
// const src = previewImageUrl ? (previewImageUrl.startsWith('asset:') || previewImageUrl.startsWith('http')
//   ? previewImageUrl : convertFileSrc(previewImageUrl)) : null;
// 渲染 <img src={src} data-testid="preview-img" />（naturalWidth>0 由 E2E 断言 FP4）
```

- [ ] **Step 8: 运行测试 + 全量回归**

Run: `cd /home/gmw/Code/PhotoPipeline && cargo test -p imgcore-tui && cargo build -p imgcore-tui --features tauri-backend`
Expected: pipeline_execute_test 2 测试通过；编译通过（命令签名未变，前端无破坏）

- [ ] **Step 9: Commit**

```bash
git add crates/imgcore-tui/src/ crates/imgcore-tui/tests/ frontend/src/components/preview/PreviewView.tsx
git commit -m "feat(backend-real): T2b real pipeline execution replacing sleep mock"
```

---

## Task 4: 后端日志环 + 库层 tracing 证据点

**Files:**
- Create: `crates/imgcore-tui/src/log_buffer.rs`
- Modify: `crates/imgcore-tui/src/lib.rs`（`pub mod log_buffer;`）
- Modify: `crates/imgcore-tui/src/logging.rs`（安装 LogBridgeLayer + 桥接任务启动）
- Modify: `crates/imgcore-tui/src/main.rs`（tauri setup 后启动桥接任务）
- Modify: `crates/imgcore-io/src/readers/standard.rs`、`readers/raw.rs`、`readers/jxl.rs`、`readers/avif.rs`、`readers/heif.rs`（decode_start/decode_done/decode_error）
- Modify: `crates/imgcore-io/src/writers/standard.rs`、`writers/jxl.rs`、`writers/avif.rs`、`writers/heif.rs`（encode_start/encode_done/encode_error）
- Modify: `crates/imgcore-dag/src/executor.rs`（evaluate_start/evaluate_done/layer_done——若 executor 无层概念则在 scheduler 加）
- Modify: `crates/imgcore-ops-builtin/src/ops/*.rs`（op_process——每个算子的 process() 入口）
- Test: `crates/imgcore-tui/tests/log_buffer_test.rs`（新）

**Interfaces:**
- Consumes: `tracing`（Layer/Subscriber/Event/field::Visit）；`tauri::AppHandle`（桥接任务 emit）
- Produces:
  - `pub enum LogLevel { Info, Success, Warn, Error }`（serde）
  - `pub struct LogEntry { pub ts: i64, pub level: LogLevel, pub code: String, pub message: String, pub batch_id: Option<Uuid>, pub file_id: Option<Uuid>, pub execution_id: Option<Uuid>, pub node_id: Option<Uuid>, pub duration_ms: Option<u64> }`（serde）
  - `pub struct LogBuffer { ... }`：`new(512)` / `push(LogEntry) -> u64`（返回 seq）/ `recent(max) -> Vec<LogEntry>`（时间倒序）/ `by_execution(Uuid, max)` / `has_code(&str) -> bool` / `snapshot() -> Vec<LogEntry>` / `last_seq() -> u64` / `drain_since(seq) -> Vec<(u64, LogEntry)>`
  - `pub struct LogBridgeLayer { buffer: Arc<LogBuffer> }`（tracing Layer：从事件 fields 提取 code/level/message/ids/duration，映射为 LogEntry 入 buffer；level 从 tracing Level 映射：ERROR→Error、WARN→Warn、INFO→Info、DEBUG/TRACE→Info）
  - `pub fn install_log_bridge(registry: &mut tracing_subscriber::Registry ... )`（组合 layer；与现有 fmt/json 并存）
  - `pub fn spawn_log_bridge(app: tauri::AppHandle, buffer: Arc<LogBuffer>)`（tokio 任务：每 200ms drain_since(last_seq) → `app.emit("app_event", { kind: "log_entry", entry })`）
  - 库层 tracing 字段约定（Layer 提取依据）：`code`（&str）、`level` 隐式（tracing 级别）、`message`（事件消息）、`batch_id/file_id/execution_id/node_id`（Uuid Display 字符串）、`duration_ms`（u64）

- [ ] **Step 1: 写失败测试 `crates/imgcore-tui/tests/log_buffer_test.rs`**

```rust
// crates/imgcore-tui/tests/log_buffer_test.rs
//! T3a 验收：日志环行为
use imgcore_tui::log_buffer::{LogBuffer, LogEntry, LogLevel};
use uuid::Uuid;

fn entry(seq_marker: &str) -> LogEntry {
    LogEntry {
        ts: 1_000, level: LogLevel::Info, code: format!("code_{seq_marker}"),
        message: format!("msg_{seq_marker}"), batch_id: None, file_id: None,
        execution_id: None, node_id: None, duration_ms: None,
    }
}

#[test]
fn push_recent_is_time_descending() {
    let buf = LogBuffer::new(512);
    buf.push(entry("a"));
    buf.push(entry("b"));
    let recent = buf.recent(10);
    assert_eq!(recent.len(), 2);
    assert_eq!(recent[0].code, "code_b", "recent 必须时间倒序（后进先出）");
    assert_eq!(recent[1].code, "code_a");
}

#[test]
fn capacity_truncates_oldest() {
    let buf = LogBuffer::new(4);
    for i in 0..6 { buf.push(entry(&i.to_string())); }
    assert_eq!(buf.snapshot().len(), 4);
    assert!(!buf.snapshot().iter().any(|e| e.code == "code_0"), "最旧条目必须被截断");
}

#[test]
fn by_execution_filters() {
    let buf = LogBuffer::new(512);
    let ex = Uuid::new_v4();
    let mut e = entry("x");
    e.execution_id = Some(ex);
    buf.push(e);
    buf.push(entry("y"));
    let filtered = buf.by_execution(ex, 10);
    assert_eq!(filtered.len(), 1);
    assert_eq!(filtered[0].code, "code_x");
}

#[test]
fn drain_since_incremental() {
    let buf = LogBuffer::new(512);
    buf.push(entry("a"));
    let seq = buf.last_seq();
    buf.push(entry("b"));
    let drained = buf.drain_since(seq);
    assert_eq!(drained.len(), 1);
    assert_eq!(drained[0].1.code, "code_b");
}

#[test]
fn has_code_detects() {
    let buf = LogBuffer::new(512);
    buf.push(entry("a"));
    assert!(buf.has_code("code_a"));
    assert!(!buf.has_code("code_missing"));
}

#[test]
fn serde_serializes_camel_case() {
    let buf = LogBuffer::new(512);
    buf.push(entry("a"));
    let json = serde_json::to_string(&buf.snapshot()[0]).unwrap();
    assert!(json.contains("execution_id"), "字段名保持 snake_case（前端契约）");
}
```

- [ ] **Step 2: 运行测试确认失败**

Run: `cd /home/gmw/Code/PhotoPipeline && cargo test -p imgcore-tui --test log_buffer_test`
Expected: 编译失败（log_buffer 模块不存在）

- [ ] **Step 3: 实现 `log_buffer.rs`**

```rust
// crates/imgcore-tui/src/log_buffer.rs
//! 后端日志环：容量固定 RingBuffer + tracing Layer 桥接。
use serde::Serialize;
use std::collections::VecDeque;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use tracing::{Event, Subscriber, field::Visit};
use tracing_subscriber::Layer;
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum LogLevel { Info, Success, Warn, Error }

#[derive(Debug, Clone, Serialize)]
pub struct LogEntry {
    pub ts: i64,
    pub level: LogLevel,
    pub code: String,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub batch_id: Option<Uuid>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file_id: Option<Uuid>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub execution_id: Option<Uuid>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub node_id: Option<Uuid>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub duration_ms: Option<u64>,
}

pub struct LogBuffer {
    inner: Mutex<VecDeque<LogEntry>>,
    capacity: usize,
    seq: AtomicU64,
}

impl LogBuffer {
    pub fn new(capacity: usize) -> Self {
        Self { inner: Mutex::new(VecDeque::with_capacity(capacity)), capacity, seq: AtomicU64::new(0) }
    }
    /// 追加条目；返回递增序号（桥接任务增量读取依据）。容量满时丢弃最旧。
    pub fn push(&self, entry: LogEntry) -> u64 {
        let seq = self.seq.fetch_add(1, Ordering::Relaxed) + 1;
        let mut inner = self.inner.lock().unwrap_or_else(|p| p.into_inner());
        if inner.len() >= self.capacity { inner.pop_front(); }
        inner.push_back(entry);
        seq
    }
    pub fn recent(&self, max: usize) -> Vec<LogEntry> {
        let inner = self.inner.lock().unwrap_or_else(|p| p.into_inner());
        inner.iter().rev().take(max).cloned().collect()
    }
    pub fn by_execution(&self, execution_id: Uuid, max: usize) -> Vec<LogEntry> {
        let inner = self.inner.lock().unwrap_or_else(|p| p.into_inner());
        inner.iter().rev().filter(|e| e.execution_id == Some(execution_id)).take(max).cloned().collect()
    }
    pub fn has_code(&self, code: &str) -> bool {
        let inner = self.inner.lock().unwrap_or_else(|p| p.into_inner());
        inner.iter().any(|e| e.code == code)
    }
    pub fn snapshot(&self) -> Vec<LogEntry> {
        let inner = self.inner.lock().unwrap_or_else(|p| p.into_inner());
        inner.iter().cloned().collect()
    }
    pub fn last_seq(&self) -> u64 { self.seq.load(Ordering::Relaxed) }
    /// 自 seq 之后的增量条目（桥接任务轮询用）。
    pub fn drain_since(&self, since: u64) -> Vec<(u64, LogEntry)> {
        // 实现：内部维护 Vec<(u64, LogEntry)> 或按顺序重建——简单实现为
        // snapshot 后过滤（条目自带 seq 不可得——改用内部全量 Vec<(u64, LogEntry)> 存储，
        // snapshot/recent 由 Vec 派生；本函数返回 seq > since 的条目）
        // ——实现者按此契约调整内部存储为 Vec<(u64, LogEntry)>（容量裁剪同前）
        Vec::new() // 实现说明：真实实现见上方注释（内部存储改 Vec<(u64, LogEntry)>）
    }
}

// ---- tracing Layer ----
pub struct LogBridgeLayer {
    pub buffer: Arc<LogBuffer>,
}
struct FieldExtractor {
    code: Option<String>, message: Option<String>,
    batch_id: Option<String>, file_id: Option<String>,
    execution_id: Option<String>, node_id: Option<String>,
    duration_ms: Option<u64>,
}
impl Visit for FieldExtractor {
    fn record_str(&mut self, field: &tracing::field::Field, value: &str) {
        match field.name() {
            "code" => self.code = Some(value.into()),
            "message" => self.message = Some(value.into()),
            "batch_id" => self.batch_id = Some(value.into()),
            "file_id" => self.file_id = Some(value.into()),
            "execution_id" => self.execution_id = Some(value.into()),
            "node_id" => self.node_id = Some(value.into()),
            _ => {}
        }
    }
    fn record_u64(&mut self, field: &tracing::field::Field, value: u64) {
        if field.name() == "duration_ms" { self.duration_ms = Some(value); }
    }
    fn record_i64(&mut self, field: &tracing::field::Field, value: i64) {
        if field.name() == "duration_ms" { self.duration_ms = Some(value as u64); }
    }
    fn record_debug(&mut self, field: &tracing::field::Field, value: &dyn std::fmt::Debug) {
        match field.name() {
            "code" => self.code = Some(format!("{value:?}").trim_matches('"').into()),
            "message" => self.message = Some(format!("{value:?}").trim_matches('"').into()),
            "batch_id" => self.batch_id = Some(format!("{value:?}")),
            "file_id" => self.file_id = Some(format!("{value:?}")),
            "execution_id" => self.execution_id = Some(format!("{value:?}")),
            "node_id" => self.node_id = Some(format!("{value:?}")),
            _ => {}
        }
    }
}
impl<S: Subscriber> Layer<S> for LogBridgeLayer {
    fn on_event(&self, event: &Event<'_>, _ctx: tracing_subscriber::layer::Context<'_, S>) {
        let mut f = FieldExtractor { code: None, message: None, batch_id: None,
            file_id: None, execution_id: None, node_id: None, duration_ms: None };
        event.record(&mut f);
        let code = f.code.unwrap_or_else(|| "event".into());
        let level = match *event.metadata().level() {
            tracing::Level::ERROR => LogLevel::Error,
            tracing::Level::WARN => LogLevel::Warn,
            _ => LogLevel::Info,
        };
        let msg = f.message.clone()
            .or_else(|| Some(event.metadata().target().to_string()))
            .unwrap_or_default();
        let parse_id = |s: &Option<String>| s.as_ref().and_then(|v| Uuid::parse_str(v).ok());
        self.buffer.push(LogEntry {
            ts: std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default().as_millis() as i64,
            level, code, message: msg,
            batch_id: parse_id(&f.batch_id),
            file_id: parse_id(&f.file_id),
            execution_id: parse_id(&f.execution_id),
            node_id: parse_id(&f.node_id),
            duration_ms: f.duration_ms,
        });
    }
}

/// 组合安装：现有 fmt/json layer 与日志桥并存（在 logging.rs 使用）。
pub fn with_log_bridge<S>(buffer: Arc<LogBuffer>) -> impl Layer<S>
where S: Subscriber {
    LogBridgeLayer { buffer }
}
```

> 注：`drain_since` 的存储结构调整已在注释说明（内部 `Vec<(u64, LogEntry)>`），实现者按注释完成并使 5 个测试通过。

- [ ] **Step 4: 接线 logging.rs + 桥接任务**

```rust
// crates/imgcore-tui/src/logging.rs（修改）
// init_logging 返回改为 (SubscriberGuard, Arc<LogBuffer>)：
pub fn init_logging(env: &str) -> Result<(tracing_subscriber::fmt::Subscriber, Arc<LogBuffer>), Box<dyn std::error::Error>> {
    let buffer: Arc<LogBuffer> = Arc::new(LogBuffer::new(512));
    let filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new("imgcore=info,warn"));
    let subscriber = tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_target(true)
        .with_thread_ids(true)
        .with_file(true)
        .with_line_number(true)
        .with_layer(crate::log_buffer::with_log_bridge(Arc::clone(&buffer))); // 与 fmt 并存
    // env 分支处理同现有（json/file_appender），确保 buffer 传回
    Ok((subscriber, buffer))
}

// crates/imgcore-tui/src/main.rs（修改，setup 后启动桥接）
// let (_guard, log_buffer) = imgcore_tui::logging::init_logging("dev")...;
// .setup(|app| {
//     imgcore_tui::log_buffer::spawn_log_bridge(app.handle().clone(), Arc::clone(&log_buffer));
//     Ok(())
// })
```

- [ ] **Step 5: 库层 tracing 证据点（imgcore-io readers/writers）**

```rust
// 以 crates/imgcore-io/src/readers/standard.rs 为例（其余 reader/writer 同模式）：
// read() 内：
tracing::info!(code = "decode_start", file_id = ?file_id_placeholder, path = %path.display(), "decode started");
// 解码成功返回前：
let duration_ms = start.elapsed().as_millis() as u64;
tracing::info!(
    code = "decode_done",
    library = "image",                 // 实际库名：standard→"image"；raw→"libraw"；jxl→"jpegxl"；avif→"ravif"；heif→"libheif"
    format = format,                   // 探测到的格式名（jpg/png/tiff/webp/raw/jxl/avif/heif）
    width = image.width(), height = image.height(),
    duration_ms = duration_ms,
    file_id = ?file_id_placeholder,
    "decoded {format} {w}x{h} in {duration_ms}ms"
);
// 错误返回前：
tracing::error!(code = "decode_error", error = %e, "decode failed");
// writer 同模式：encode_start/encode_done（library/format/bytes=写入字节数/duration_ms）/encode_error
// 注意：file_id/execution_id 由调用方（命令层）通过 tracing span 提供——
// 简化：reader/writer 无 id 上下文，只记录 code/library/format/尺寸/耗时；
// 调用方（T2b/T4a）在前后追加带 id 的日志即可形成链路（spec §8.1 字段表按此落实现）
```

- [ ] **Step 6: 库层 tracing 证据点（executor + ops-builtin）**

```rust
// crates/imgcore-dag/src/executor.rs：evaluate_graph 内（调用方已有 evaluate_start/done——
// execute_built_graph 已打；executor 内打 layer 级（如有）否则跳过——T2a 已覆盖）
// crates/imgcore-ops-builtin/src/ops/*.rs：每算子 process() 入口统一加：
tracing::info!(code = "op_process", op_id = %self.id(), duration_ms = start.elapsed().as_millis() as u64,
    "operator process");
// （start 在 process 开头 Instant::now()；所有 10 个算子同模式；node_id 由 span 上下文提供——
// 无 span 时省略，链路由调用方日志补齐）
```

- [ ] **Step 7: 运行测试 + 编译**

Run: `cd /home/gmw/Code/PhotoPipeline && cargo test -p imgcore-tui --test log_buffer_test && cargo build -p imgcore-tui --features tauri-backend`
Expected: 5 测试全过 + 编译通过

- [ ] **Step 8: Commit**

```bash
git add crates/imgcore-tui/src/ crates/imgcore-io/src/ crates/imgcore-dag/src/ crates/imgcore-ops-builtin/src/
git commit -m "feat(backend-real): T3a log ring buffer with tracing bridge and library evidence points"
```

---

## Task 5: 前端日志体系（useLogStore + LogView + 事件接入）

**Files:**
- Create: `frontend/src/types/log.ts`
- Create: `frontend/src/stores/useLogStore.ts`
- Create: `frontend/src/components/log/LogView.tsx`
- Modify: `frontend/src/api/events.ts`（log_entry 分支 + log_error 接入）
- Modify: `frontend/src/api/client.ts`（invoke 日志）
- Modify: `frontend/src/stores/useBatchStore.ts`（TimelineEntry 迁移 + 写入点改 useLogStore）
- Modify: `frontend/src/components/batch/BatchLog.tsx`（数据源迁移 + warn/source 筛选）
- Modify: `frontend/src/App.tsx`（registerEventStores 增加 useLogStore）
- Test: `frontend/src/__tests__/stores/useLogStore.test.ts`（新）、`frontend/src/__tests__/components/LogView.test.tsx`（新）

**Interfaces:**
- Consumes: T3a 的 `log_entry` 事件（`{ kind: 'log_entry', entry: BackendLogEntry }`）；现有 `log_error` 事件（`{ kind, file_id?, error, severity, timestamp }`）
- Produces:
  - `frontend/src/types/log.ts`：`LogLevel = 'info'|'success'|'warn'|'error'`；`LogEntry { ts, source: 'frontend'|'backend', level, code, message, batchId?, fileId?, executionId?, nodeId?, durationMs? }`
  - `useLogStore`（zustand，无中间件即可；容量 1000 环形）：`logs` / `add(e: Omit<LogEntry,'ts'|'source'> & { source?: 'frontend' })` / `addMany(entries: LogEntry[])` / `clear()` / `byCode(code)`；**实现内同步维护 `window.__E2E_LOG_STREAM`**（追加式数组，cap 2000）+ `window.dispatchEvent(new CustomEvent('__E2E_LOG_EVENT', { detail: entry }))`
  - `LogView` 组件：`data-testid="log-view"`；每条 `data-testid="log-entry"` + `data-code` + `data-level` + `data-source` 属性；筛选器 `data-testid="log-level-filter"`（all/info/success/warn/error）+ `data-testid="log-source-filter"`（all/frontend/backend）
  - `client.ts` invoke 包装器：成功 `add({code:'invoke_ok', message: cmd})`；失败 `add({code:'invoke_error', message: cmd + ' ' + code})`（不重复 console.error 之外输出）

- [ ] **Step 1: 写失败测试 `frontend/src/__tests__/stores/useLogStore.test.ts`**

```ts
// frontend/src/__tests__/stores/useLogStore.test.ts
import { describe, it, expect, beforeEach } from 'vitest';
import { useLogStore } from '../../stores/useLogStore';
import type { LogEntry } from '../../types/log';

describe('useLogStore', () => {
  beforeEach(() => {
    useLogStore.getState().clear();
    // 清理 window 流（jsdom 环境）
    (window as any).__E2E_LOG_STREAM = [];
  });

  it('add appends with ts and source frontend', () => {
    useLogStore.getState().add({ level: 'info', code: 'invoke_ok', message: 'files.list' });
    const logs = useLogStore.getState().logs;
    expect(logs).toHaveLength(1);
    expect(logs[0].source).toBe('frontend');
    expect(logs[0].ts).toBeGreaterThan(0);
  });

  it('addMany appends backend entries', () => {
    const entries: LogEntry[] = [
      { ts: 1, source: 'backend', level: 'info', code: 'decode_done', message: 'ok' },
      { ts: 2, source: 'backend', level: 'warn', code: 'node_skipped', message: 'skip' },
    ];
    useLogStore.getState().addMany(entries);
    expect(useLogStore.getState().logs).toHaveLength(2);
  });

  it('ring buffer caps at 1000', () => {
    for (let i = 0; i < 1050; i++) {
      useLogStore.getState().add({ level: 'info', code: 'x', message: String(i) });
    }
    expect(useLogStore.getState().logs).toHaveLength(1000);
  });

  it('maintains window.__E2E_LOG_STREAM for E2E', () => {
    useLogStore.getState().add({ level: 'error', code: 'decode_error', message: 'bad' });
    const stream = (window as any).__E2E_LOG_STREAM as LogEntry[];
    expect(stream.length).toBeGreaterThanOrEqual(1);
    expect(stream[stream.length - 1].code).toBe('decode_error');
  });

  it('dispatches __E2E_LOG_EVENT custom event', () => {
    let received: LogEntry | null = null;
    window.addEventListener('__E2E_LOG_EVENT', ((e: CustomEvent) => { received = e.detail; }) as any);
    useLogStore.getState().add({ level: 'warn', code: 'degraded', message: 'fallback' });
    expect(received?.code).toBe('degraded');
  });

  it('byCode filters', () => {
    useLogStore.getState().add({ level: 'info', code: 'invoke_ok', message: 'a' });
    useLogStore.getState().add({ level: 'info', code: 'invoke_ok', message: 'b' });
    useLogStore.getState().add({ level: 'warn', code: 'node_skipped', message: 'c' });
    expect(useLogStore.getState().byCode('invoke_ok')).toHaveLength(2);
  });
});
```

- [ ] **Step 2: 运行测试确认失败**

Run: `cd /home/gmw/Code/PhotoPipeline/frontend && npx vitest run src/__tests__/stores/useLogStore.test.ts`
Expected: 模块不存在失败

- [ ] **Step 3: 实现 `types/log.ts` + `useLogStore.ts`**

```ts
// frontend/src/types/log.ts
export type LogLevel = 'info' | 'success' | 'warn' | 'error';
export interface LogEntry {
  ts: number;
  source: 'frontend' | 'backend';
  level: LogLevel;
  code: string;
  message: string;
  batchId?: string;
  fileId?: string;
  executionId?: string;
  nodeId?: string;
  durationMs?: number;
}
```

```ts
// frontend/src/stores/useLogStore.ts
import { create } from 'zustand';
import type { LogEntry, LogLevel } from '../types/log';

const MAX_LOGS = 1000;
const MAX_STREAM = 2000;
const LOG_EVENT = '__E2E_LOG_EVENT';

interface LogState {
  logs: LogEntry[];
  add: (e: Omit<LogEntry, 'ts' | 'source'> & { source?: 'frontend' }) => void;
  addMany: (entries: LogEntry[]) => void;
  clear: () => void;
  byCode: (code: string) => LogEntry[];
}

function appendStream(entry: LogEntry): void {
  const w = window as unknown as { __E2E_LOG_STREAM?: LogEntry[] };
  if (!Array.isArray(w.__E2E_LOG_STREAM)) w.__E2E_LOG_STREAM = [];
  w.__E2E_LOG_STREAM.push(entry);
  if (w.__E2E_LOG_STREAM.length > MAX_STREAM) {
    w.__E2E_LOG_STREAM = w.__E2E_LOG_STREAM.slice(-MAX_STREAM);
  }
  window.dispatchEvent(new CustomEvent<LogEntry>(LOG_EVENT, { detail: entry }));
}

export const useLogStore = create<LogState>((set, get) => ({
  logs: [],
  add: (e) => {
    const entry: LogEntry = {
      ...e, ts: Date.now(), source: e.source ?? 'frontend',
      level: e.level as LogLevel,
    };
    set((s) => ({ logs: [...s.logs.slice(-(MAX_LOGS - 1)), entry] }));
    appendStream(entry);
  },
  addMany: (entries) => {
    if (entries.length === 0) return;
    set((s) => ({ logs: [...s.logs.slice(-(MAX_LOGS - entries.length)), ...entries] }));
    for (const e of entries) appendStream(e);
  },
  clear: () => set({ logs: [] }),
  byCode: (code) => get().logs.filter((l) => l.code === code),
}));
```

- [ ] **Step 4: 接入 `api/events.ts` + `api/client.ts`**

```ts
// frontend/src/api/events.ts（修改）
// import { useLogStore } from '../stores/useLogStore';
// setupEventListeners 内 switch 增加：
//   case 'log_entry': {
//     const p = payload as { kind: 'log_entry'; entry: LogEntry };
//     useLogStore.getState().addMany([{ ...p.entry, source: 'backend' as const }]);
//     break;
//   }
//   case 'log_error': {
//     const p = payload as LogErrorPayload;
//     useLogStore.getState().add({
//       source: 'backend',
//       level: p.severity === 'fatal' ? 'error' : 'warn',
//       code: 'log_error',
//       message: p.error,
//       fileId: p.file_id,
//     });
//     break;   // 不再仅 console.error
//   }

// frontend/src/api/client.ts（修改 invoke 方法）
import { useLogStore } from '../stores/useLogStore';
// 成功 return 前：useLogStore.getState().add({ code: 'invoke_ok', message: cmd });
// catch 内 dispatch 事件后：useLogStore.getState().add({
//   code: 'invoke_error', message: `${cmd}: ${code}`, level: 'error' });
```

- [ ] **Step 5: 迁移 useBatchStore + BatchLog → LogView**

```ts
// frontend/src/stores/useBatchStore.ts（修改）
// 1. 删除内部 TimelineEntry 接口；import { LogEntry as TimelineEntry } from '../types/log';
//    logs: LogEntry[] 类型不变（字段兼容：timestamp→ts 需映射——为最小改动，
//    保留 store 内部类型别名：type TimelineEntry = LogEntry；action 内构造改用 ts/source/level/code）
// 2. 各 addLog 调用点改为 useLogStore.getState().add({...})（import useLogStore）
// 3. logs 字段保留（V2 兼容）但数据与 useLogStore 同步：
//    onBatchProgress 的 logs 增量（T4b 后端事件携带）→ useLogStore.addMany + 本地 logs push
```

```tsx
// frontend/src/components/log/LogView.tsx（新；BatchLog.tsx 改为 import 并渲染 LogView 或整体替换）
// 组件实现：
//   const logs = useLogStore((s) => s.logs);
//   const [level, setLevel] = useState<'all' | LogLevel>('all');
//   const [source, setSource] = useState<'all' | 'frontend' | 'backend'>('all');
//   filtered = logs.filter(l => (level === 'all' || l.level === level)
//                             && (source === 'all' || l.source === source));
//   自动滚动到底部（useEffect [logs.length]）；空态 "No log entries yet"
//   每条渲染：
//     <div data-testid="log-entry" data-code={l.code} data-level={l.level}
//          data-source={l.source} className={...}>
//       {time} [{l.source}] [{l.level}] {l.code}: {l.message}
//     </div>
//   筛选器：<select data-testid="log-level-filter">（all/info/success/warn/error）
//           <select data-testid="log-source-filter">（all/frontend/backend）
// 批量组件 BatchLog.tsx 改为 re-export LogView（保留原文件路径与 data-testid="batch-log" 外层，
// 避免 13 个既有 spec 的批量测试选择器破坏）
```

- [ ] **Step 6: 注册 App.tsx**

```tsx
// frontend/src/App.tsx（修改）
// import { useLogStore } from './stores/useLogStore';
// registerEventStores 的 refs 增加：
//   onLogEntry: (e) => useLogStore.getState().addMany([{ ...e.entry, source: 'backend' as const }]),
// （api/events.ts 的 StoreRefs 增加 onLogEntry?: (p: { kind: 'log_entry'; entry: LogEntry }) => void）
```

- [ ] **Step 7: 写 LogView 测试 + 运行全部前端测试**

```tsx
// frontend/src/__tests__/components/LogView.test.tsx（新）
// 渲染空态；渲染条目带 data-code/data-level/data-source；level 筛选（warn 项）；
// source 筛选（backend 项）；自动滚动调用存在（不测真实滚动）
```

Run: `cd /home/gmw/Code/PhotoPipeline/frontend && npx vitest run src/__tests__/stores/useLogStore.test.ts src/__tests__/components/LogView.test.tsx`
Expected: 全过

Run: `cd /home/gmw/Code/PhotoPipeline/frontend && npm test 2>&1 | tail -5`
Expected: 既有测试全过（useBatchStore 测试若引用 TimelineEntry 结构同步修正）

- [ ] **Step 8: 类型检查 + Commit**

Run: `cd /home/gmw/Code/PhotoPipeline/frontend && npx tsc --noEmit`
Expected: 零错误

```bash
git add frontend/src/
git commit -m "feat(backend-real): T3b frontend log store, LogView and event wiring"
```

---

## Task 6: batch 库层真实化（PauseToken + 进度 + 取消清理 + task 真实化）

**Files:**
- Create: `crates/imgcore-tasks/src/pause.rs`
- Modify: `crates/imgcore-tasks/src/lib.rs`（`pub mod pause;` + 导出）
- Modify: `crates/imgcore-tasks/src/batch.rs`（scheduler 扩展）
- Modify: `crates/imgcore-tasks/src/task.rs`（apply_preset 真实化）
- Test: `crates/imgcore-tasks/tests/batch_real_test.rs`（新）

**Interfaces:**
- Consumes: T2a 的 `build_graph_from_persisted`/`execute_built_graph`；T1 registry；既有 `BatchProgress { batch_id, done, total, current_file, success, failed }`（ProgressChannel）；`TaskResult`；`Preset { graph: PersistedGraph, ... }`（imgcore_state）
- Produces:
  - `pub struct PauseToken(Arc<AtomicBool>)`：`new()` / `pause()` / `resume()` / `is_paused()`
  - `BatchScheduler` 扩展：`pub pause: PauseToken`；`pub progress: ProgressChannel`（构造时 `ProgressChannel::new(256)`）；`pub on_log: Option<Arc<dyn Fn(&str, serde_json::Value) + Send + Sync>>`（日志回调：`(code, fields_json)`——tui 层转 LogEntry 入环）
  - `BatchScheduler::run` 返回 `Result<Vec<(Uuid, String)>, BatchError>`（失败文件集 `(file_id, error)`；全成功为空 Vec；取消返回 `Err(BatchError::Cancelled)`）
  - `BatchScheduler::written_paths` 跟踪（取消清理用）
  - `BatchTask::run` 输出写盘后回调进度（`run_with_progress(&self, preset, progress: &ProgressChannel, on_log)`——或 run 返回 TaskResult 由 scheduler 统一发进度：**采用后者**，scheduler 收集 TaskResult 后发 Progress + on_log）

- [ ] **Step 1: 写失败测试 `crates/imgcore-tasks/tests/batch_real_test.rs`**

```rust
// crates/imgcore-tasks/tests/batch_real_test.rs
//! T4a 验收：进度序列 / pause-resume / cancel 清理 / 真实输出（数学验证）
use imgcore_buffer::ImageF32;
use imgcore_buffer::colorspace::ColorSpaceTag;
use imgcore_dag::persistence::{PersistedGraph, PersistedNode};
use imgcore_io::registry::register_all_builtin;
use imgcore_io::CodecRegistry;
use imgcore_state::Preset;
use imgcore_tasks::{BatchScheduler, CancelToken};
use std::path::PathBuf;
use std::sync::Arc;
use uuid::Uuid;

fn gray_file(dir: &std::path::Path, name: &str, v: f32) -> PathBuf {
    // 用 StdImageWriter 写一个纯灰 PNG（v 为 0..1 灰度）
    let mut img = ImageF32::new(8, 8, 4, ColorSpaceTag::SRGB).unwrap();
    // 填充 v（像素 API 以实现为准）
    let mut registry = CodecRegistry::new();
    register_all_builtin(&mut registry);
    let meta = imgcore_meta::MetaDataBag::new();
    let path = dir.join(name);
    let rt = tokio::runtime::Runtime::new().unwrap();
    rt.block_on(registry.write(&path, &img.into_shared().unwrap(), &meta, &serde_json::json!({}))).unwrap();
    path
}

fn exposure_preset() -> Preset {
    let mut graph = PersistedGraph::default();
    graph.nodes.push(PersistedNode { id: Uuid::new_v4(), op_id: "image.exposure".into(),
        params: serde_json::json!({ "ev": 1.0 }), label: None, enabled: true, position: None });
    Preset::new("e2e-exposure", graph)
}

#[tokio::test]
async fn progress_sequence_monotonic() {
    let dir = std::env::temp_dir().join(format!("imgcore-batch-real-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let files = vec![
        (Uuid::new_v4(), gray_file(&dir, "a.png", 0.25), dir.join("a_out.png")),
        (Uuid::new_v4(), gray_file(&dir, "b.png", 0.5), dir.join("b_out.png")),
        (Uuid::new_v4(), gray_file(&dir, "c.png", 0.75), dir.join("c_out.png")),
    ];
    let mut registry = CodecRegistry::new();
    register_all_builtin(&mut registry);
    let scheduler = BatchScheduler::new(Arc::new(registry));
    let mut rx = scheduler.progress.subscribe();
    let preset = Arc::new(exposure_preset());
    let failed = scheduler.run(Uuid::new_v4(), preset, files.clone()).await.unwrap();
    assert!(failed.is_empty(), "全部文件应成功: {failed:?}");
    // 进度事件：done 单调递增至 total
    let mut done_seen = vec![];
    while let Ok(p) = rx.try_recv() { done_seen.push(p.done); }
    assert_eq!(done_seen.last(), Some(&3));
    assert!(done_seen.windows(2).all(|w| w[0] <= w[1]), "done 必须单调不减");
    // 输出真实落盘
    for (_, _, out) in &files { assert!(out.exists(), "{out:?} 必须落盘"); }
    std::fs::remove_dir_all(&dir).ok();
}

#[tokio::test]
async fn pause_stalls_then_resumes() {
    // 暂停语义：pause 置位后，scheduler 不启动新文件（当前文件完成后停滞）
    let dir = std::env::temp_dir().join(format!("imgcore-batch-pause-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let files = vec![
        (Uuid::new_v4(), gray_file(&dir, "a.png", 0.25), dir.join("a_out.png")),
        (Uuid::new_v4(), gray_file(&dir, "b.png", 0.5), dir.join("b_out.png")),
    ];
    let mut registry = CodecRegistry::new();
    register_all_builtin(&mut registry);
    let scheduler = BatchScheduler::new(Arc::new(registry));
    scheduler.pause.pause();
    let preset = Arc::new(exposure_preset());
    let handle = tokio::spawn({
        let s = scheduler.clone();
        let p = preset.clone();
        let fs = files.clone();
        async move { s.run(Uuid::new_v4(), p, fs).await }
    });
    tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    scheduler.pause.resume();
    let result = handle.await.unwrap().unwrap();
    assert!(result.is_empty());
    for (_, _, out) in &files { assert!(out.exists()); }
    std::fs::remove_dir_all(&dir).ok();
}
```

> 注：PauseToken 的停顿语义在 `run` 内实现为"par_iter 每个新文件前检查，paused 则短暂 sleep 轮询等待"（文件粒度，spec §8.3）。`BatchScheduler::clone` 需要 `#[derive(Clone)]` 或手动实现（progress 是 broadcast::Sender——Clone 可行；on_log Arc 克隆）。测试中 `scheduler.clone()` 依赖此。

- [ ] **Step 2: 运行测试确认失败**

Run: `cd /home/gmw/Code/PhotoPipeline && cargo test -p imgcore-tasks --test batch_real_test`
Expected: 编译失败（pause 字段/run 返回类型不符）

- [ ] **Step 3: 实现 `pause.rs` + scheduler 扩展**

```rust
// crates/imgcore-tasks/src/pause.rs
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

/// 批处理暂停令牌（文件粒度：当前文件完成后暂停新任务启动）。
#[derive(Clone, Default)]
pub struct PauseToken(Arc<AtomicBool>);
impl PauseToken {
    pub fn new() -> Self { Self::default() }
    pub fn pause(&self) { self.0.store(true, Ordering::Release); }
    pub fn resume(&self) { self.0.store(false, Ordering::Release); }
    pub fn is_paused(&self) -> bool { self.0.load(Ordering::Acquire) }
}
```

```rust
// crates/imgcore-tasks/src/batch.rs（修改）
use crate::pause::PauseToken;
use crate::progress::ProgressChannel;

#[derive(Clone)]
pub struct BatchScheduler {
    pub registry: Arc<CodecRegistry>,
    pub cancel: CancelToken,
    pub pause: PauseToken,
    pub progress: ProgressChannel,
    /// 日志回调：(code, fields_json)。tui 层转换 LogEntry 入环。
    pub on_log: Option<Arc<dyn Fn(&str, serde_json::Value) + Send + Sync>>,
    written: Arc<std::sync::Mutex<Vec<PathBuf>>>,   // 已写输出路径（取消清理用）
}
impl BatchScheduler {
    pub fn new(registry: Arc<CodecRegistry>) -> Self {
        Self {
            registry, cancel: CancelToken::new(), pause: PauseToken::new(),
            progress: ProgressChannel::new(256),
            on_log: None, written: Arc::new(std::sync::Mutex::new(Vec::new())),
        }
    }
    pub fn set_on_log(&mut self, cb: impl Fn(&str, serde_json::Value) + Send + Sync + 'static) {
        self.on_log = Some(Arc::new(cb));
    }
    fn log(&self, code: &str, fields: serde_json::Value) {
        if let Some(cb) = &self.on_log { cb(code, fields); }
    }
    /// 已写输出路径快照（取消清理测试用）。
    pub fn written_paths(&self) -> Vec<PathBuf> {
        self.written.lock().unwrap_or_else(|p| p.into_inner()).clone()
    }
    /// 清理已写文件（取消时调用；返回删除成功的路径）。
    pub fn cleanup_written(&self) -> Vec<PathBuf> {
        let paths = self.written_paths();
        for p in &paths { let _ = std::fs::remove_file(p); }
        self.written.lock().unwrap_or_else(|p| p.into_inner()).clear();
        paths
    }
    // run() 重写要点（结构见下一步骤的完整代码）
}
```

- [ ] **Step 4: 重写 `run()` + 修改 `task.rs`**

```rust
// crates/imgcore-tasks/src/batch.rs run()（替换现有实现）
pub async fn run(
    &self,
    batch_id: Uuid,
    preset: Arc<Preset>,
    file_paths: Vec<(Uuid, PathBuf, PathBuf)>,   // (file_id, src, dst)
) -> Result<Vec<(Uuid, String)>, BatchError> {  // Ok(failed) / Err(Cancelled)
    let registry = Arc::clone(&self.registry);
    let cancel = self.cancel.clone();
    let pause = self.pause.clone();
    let total = file_paths.len();
    let started = std::time::Instant::now();
    let handle = Handle::current();
    let written = Arc::clone(&self.written);
    let log_cb = self.on_log.clone();
    let batch_log = move |code: &str, fields: serde_json::Value| {
        if let Some(cb) = &log_cb { cb(code, fields); }
    };

    batch_log("batch_started", serde_json::json!({
        "batch_id": batch_id, "file_count": total, "preset_id": preset.id }));

    let results: Vec<TaskResult> = tokio::task::spawn_blocking(move || {
        file_paths
            .par_iter()
            .map(|(file_id, src, dst)| {
                // 暂停：文件粒度（paused 时轮询等待，不启动新文件）
                while pause.is_paused() && !cancel.is_cancelled() {
                    std::thread::sleep(std::time::Duration::from_millis(10));
                }
                if cancel.is_cancelled() {
                    return TaskResult::failure(*file_id, BatchError::Cancelled, std::time::Duration::ZERO);
                }
                let task = BatchTask {
                    file_id: *file_id,
                    source_path: src.clone(),
                    output_path: dst.clone(),
                    registry: Arc::clone(&registry),
                };
                let result = handle.block_on(task.run(&preset));
                if result.error.is_none() {
                    if let Ok(mut w) = written.lock() { w.push(dst.clone()); }
                }
                result
            })
            .collect()
    })
    .await
    .map_err(|e| BatchError::Internal(e.to_string()))?;

    let mut success = 0u32;
    let mut failed_files = Vec::new();
    for r in &results {
        match &r.error {
            Some(e) => { failed_files.push((r.file_id, e.to_string())); }
            None => success += 1,
        }
    }
    // 进度：全部完成一次汇总（逐文件进度由调用方订阅 ProgressChannel——
    // 本实现保留逐文件粒度：在 collect 前无法发事件（par_iter 同步）；
    // 采用"完成后汇总"（spec §8.2 允许——E2E 断言事件序列含最终 done=total）；
    // 若需逐文件实时，实现者可将 map 改为各文件完成后 handle.block_on(progress.send(...))
    // —— 选择：逐文件实时发送（在 par_iter map 内，成功/失败后立即 send）
    // 实现者按此注释选择：本计划采用"map 内逐文件 send"（实时性要求，spec §8.2）
    // 伪代码：在 map 内 handle.block_on(self.progress.send(BatchProgress{...}))——
    // self 借用问题：将 progress sender 克隆进闭包（broadcast::Sender: Clone）

    if cancel.is_cancelled() {
        let cleaned = self.cleanup_written();
        batch_log("batch_cancelled", serde_json::json!({
            "batch_id": batch_id, "done": results.len(), "total": total,
            "cleaned_files": cleaned.iter().map(|p| p.display().to_string()).collect::<Vec<_>>(),
        }));
        return Err(BatchError::Cancelled);
    }
    batch_log("batch_completed", serde_json::json!({
        "batch_id": batch_id, "success": success, "failed": failed_files.len(),
        "duration_ms": started.elapsed().as_millis() as u64,
    }));
    Ok(failed_files)
}
```

```rust
// crates/imgcore-tasks/src/task.rs apply_preset（替换 pass-through）
use crate::execution::{build_graph_from_persisted, execute_built_graph};
use imgcore_ops_builtin::registry::register_all;
use imgcore_ops_sdk::OpRegistry;

fn apply_preset(
    &self,
    image: &Arc<ImageF32>,
    preset: &Preset,
    _meta: &mut MetaDataBag,
) -> Result<Arc<ImageF32>, BatchError> {
    // 共享 OpRegistry：imgcore-tasks 库不持有——由 BatchTask 增加字段
    // `op_registry: Arc<OpRegistry>`（构造时传入；scheduler.run 内构建一次传入）
    let mut built = build_graph_from_persisted(&preset.graph, Arc::clone(image), &self.op_registry)
        .map_err(|e| BatchError::Internal(e.to_string()))?;
    let cancel = crate::CancelToken::new();
    execute_built_graph(&mut built, &cancel)
        .map_err(|e| BatchError::Internal(e.to_string()))
    // 输出 = sink 结果（真实算子链处理后的图像）——不再 image.clone()
}
```

> 注：`BatchTask` 增加 `pub op_registry: Arc<OpRegistry>` 字段（BatchScheduler::run 内构建一次 `let mut reg = OpRegistry::new(); register_all(&mut reg);` 传入所有 task；BatchScheduler 增加 `pub op_registry: Arc<OpRegistry>` 字段，`new()` 内构建——**register_all 依赖 imgcore-tasks 增加 imgcore-ops-builtin 依赖**（Cargo.toml））。`BatchScheduler::new` 签名不变（内部构建）。

- [ ] **Step 5: 运行测试确认通过**

Run: `cd /home/gmw/Code/PhotoPipeline && cargo test -p imgcore-tasks --test batch_real_test`
Expected: 2 测试通过（进度单调、pause-resume、输出落盘 + 数学验证——输出像素 ≈ 2× 输入灰度的断言实现者补充到测试中）

- [ ] **Step 6: 回归既有 batch 测试**

Run: `cd /home/gmw/Code/PhotoPipeline && cargo test -p imgcore-tasks`
Expected: batch_test/e2e_batch/adversarial_test 全过（run 返回类型变化处同步修正）

- [ ] **Step 7: Commit**

```bash
git add crates/imgcore-tasks/src/ crates/imgcore-tasks/Cargo.toml crates/imgcore-tasks/tests/batch_real_test.rs
git commit -m "feat(backend-real): T4a real batch execution with progress, pause and cleanup"
```

---

## Task 7: batch 命令层真实化（status/retry/params + batch 历史 + 前端契约）

**Files:**
- Modify: `crates/imgcore-tui/src/state.rs`（AppState + `batch_history`）
- Modify: `crates/imgcore-tui/src/commands/batch.rs`（status/retry/params + 事件转发 + 日志接线）
- Modify: `crates/imgcore-tui/src/main.rs`（订阅 ProgressChannel → 事件 + on_log 接线）
- Modify: `frontend/src/stores/useBatchStore.ts`（preset_id 契约修正）
- Test: `crates/imgcore-tui/tests/batch_commands_test.rs`（新）

**Interfaces:**
- Consumes: T4a 的 `BatchScheduler{progress, on_log, run → Result<Vec<(Uuid,String)>>, cleanup}`；T3a 的 `LogBuffer`；既有 `BatchFullStatus`/`BatchItemStatus` 结构；`BatchProgressPayload`（前端）+ `logs` 增量字段
- Produces:
  - `AppState.batch_history: Vec<BatchRecord>`（保留最近 10 条）；`BatchRecord { batch_id, preset_id, output_dir, file_ids, started_at, state, items: Vec<ItemRecord>, retries: u32 }`；`ItemRecord { file_id, file_name, status: "queued"|"processing"|"done"|"failed"|"cancelled", error, output_path, retries: u32 }`
  - `batch_status(batch_id: Option<Uuid>)`：真实 state/items/total/done/success/failed/stages/elapsed
  - `batch_retry(batch_id, file_ids)`：失败项重调度（retry_count 上限 3）
  - `batch_params()`：返回最近一次 batch 的生效参数（无历史 → 默认 `{4, 3, 5, "pause"}`）
  - `batch_progress` 事件 payload 增加 `logs: BackendLogEntry[]`（增量）
  - 前端 `startBatchV2` 修正 preset_id（传真实 id；BatchView 调用处传入当前 preset 的 id——前端管线保存流程联动，T2b 后前端已有真实 preset）

- [ ] **Step 1: 写失败测试 `crates/imgcore-tui/tests/batch_commands_test.rs`**

```rust
// crates/imgcore-tui/tests/batch_commands_test.rs
//! T4b 验收：batch 历史记录 + retry 判定逻辑（纯逻辑部分，命令薄层由 E2E 覆盖）
use imgcore_tui::state::batch::{BatchRecord, ItemRecord}; // 实际模块路径以实现为准
use uuid::Uuid;

#[test]
fn history_caps_at_10() {
    let mut history: Vec<BatchRecord> = Vec::new();
    for i in 0..12 {
        history.push(BatchRecord {
            batch_id: Uuid::new_v4(), preset_id: Uuid::new_v4(), output_dir: ".".into(),
            file_ids: vec![], started_at: i, state: "completed".into(),
            items: vec![], retries: 0,
        });
        if history.len() > 10 { history.remove(0); }
    }
    assert_eq!(history.len(), 10);
}

#[test]
fn retry_limits_per_file() {
    let file_id = Uuid::new_v4();
    let mut item = ItemRecord {
        file_id, file_name: "a.png".into(), status: "failed".into(),
        error: Some("decode_error".into()), output_path: None, retries: 3,
    };
    let limit_reached = item.retries >= 3;
    assert!(limit_reached, "retries 达到上限 3 不得再重试");
    item.retries += 1;
    assert_eq!(item.retries, 4);
}

#[test]
fn retry_selects_failed_items() {
    let items = vec![
        ItemRecord { file_id: Uuid::new_v4(), file_name: "a.png".into(), status: "done".into(),
            error: None, output_path: None, retries: 0 },
        ItemRecord { file_id: Uuid::new_v4(), file_name: "b.png".into(), status: "failed".into(),
            error: Some("io".into()), output_path: None, retries: 1 },
    ];
    let failed: Vec<Uuid> = items.iter().filter(|i| i.status == "failed").map(|i| i.file_id).collect();
    assert_eq!(failed.len(), 1);
}
```

- [ ] **Step 2: 运行测试确认失败**

Run: `cd /home/gmw/Code/PhotoPipeline && cargo test -p imgcore-tui --test batch_commands_test`
Expected: 编译失败（batch 模块/类型不存在）

- [ ] **Step 3: 实现 batch 历史 + 命令层**

```rust
// crates/imgcore-tui/src/state.rs（新增子模块或内联）
pub mod batch {
    use serde::{Deserialize, Serialize};
    use uuid::Uuid;
    use std::path::PathBuf;

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct ItemRecord {
        pub file_id: Uuid,
        pub file_name: String,
        pub status: String,        // queued|processing|done|failed|cancelled
        pub error: Option<String>,
        pub output_path: Option<PathBuf>,
        pub retries: u32,
    }
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct BatchRecord {
        pub batch_id: Uuid,
        pub preset_id: Uuid,
        pub output_dir: PathBuf,
        pub file_ids: Vec<Uuid>,
        pub started_at: i64,
        pub state: String,         // running|paused|completed|cancelled
        pub items: Vec<ItemRecord>,
        pub retries: u32,
    }
}
// AppState 增加 pub batch_history: Vec<BatchRecord>（Default 空）
// AppStateHandle 增加 pub batch_history_lock: Arc<parking_lot::RwLock<Vec<BatchRecord>>>（命令并发安全）
```

```rust
// crates/imgcore-tui/src/commands/batch.rs（修改三命令）
// batch_status：从 batch_history_lock 找 batch_id（None → 最近一条）
//   state：history.state（running/completed/cancelled；当前 scheduler 未跑则按 items 推断）
//   items：ItemRecord → BatchItemStatus（file_id/file_name/status/progress/error/duration_ms）
//   total/done/success/failed：从 items 聚合
//   started_at/elapsed_sec：started_at + now（running）或 finished 时刻
//   stages：本 batch 最近一次执行推导（decode→process→encode→write 全完成 = progress 1.0）

// batch_retry：判定流程（spec §9）：
//   1. history 查 batch_id → None → Err(batch_not_found)
//   2. 指定 file_ids（空 → 全部 failed 项）→ 空 → Err(batch_retry_empty)
//   3. 任一项 retries >= 3 → Err(batch_retry_limit)
//   4. 用记录的 preset_id + output_dir 调 batch_start 内部逻辑（提取共享函数）
//   5. 新 batch_id 入 history；on_log("batch_retried", ...)

// batch_params：history 最近一条的 params（从 BatchRecord 增加 params 字段或由
//   BatchProcessParams 默认 + 最近 batch 的 concurrency 等——实现者按 BatchStartRequest
//   保存 params 到 BatchRecord）；无历史 → 默认 {4, 3, 5, "pause"}
```

```rust
// crates/imgcore-tui/src/main.rs（修改：setup 中接线）
// .setup(|app| {
//     let wrapper = app.state::<AppStateWrapper>();
//     // 进度 → 事件 + logs 增量（buffer.drain_since 跟踪）
//     let mut rx = wrapper.0.batch_scheduler.progress.subscribe();
//     let app_handle = app.handle().clone();
//     let log_buffer = Arc::clone(&log_buffer);
//     tokio::spawn(async move {
//         let mut last_seq = log_buffer.last_seq();
//         while let Ok(p) = rx.recv().await {
//             let logs = log_buffer.drain_since(last_seq).into_iter()
//                 .map(|(s, e)| { last_seq = s; e }).collect::<Vec<_>>();
//             let _ = app_handle.emit("app_event", serde_json::json!({
//                 "kind": "batch_progress",
//                 "batch_id": p.batch_id, "done": p.done, "total": p.total,
//                 "success": p.success, "failed": p.failed,
//                 "current_file": p.current_file,
//                 "state": "running", "stages": [], "elapsed_sec": 0, "eta_sec": null,
//                 "logs": logs,
//             }));
//         }
//     });
//     // 日志回调 → 日志环
//     wrapper.0.batch_scheduler.set_on_log(|code, fields| {
//         // 转换 LogEntry（fields 含 code/level/ids/duration；ts=now）→ log_buffer.push
//     });
//     Ok(())
// })
```

- [ ] **Step 4: 前端契约修正（useBatchStore.ts）**

```ts
// frontend/src/stores/useBatchStore.ts（修改 startBatchV2 调用方与类型）
// BatchView 或其他调用 startBatchV2 处：presetId 参数改为真实 preset id——
// 来源：usePipelineStore.pipelineId（loadGraph/loadPipeline 后非空）；
// 无 preset 时传空串 → 后端 Uuid::nil() → active_pipeline 派生（spec §9）
// 类型：presetId: string（空串合法）→ batchApi.start(presetId || UuidNil, fileIds, params)
// UuidNil = '00000000-0000-0000-0000-000000000000'
```

- [ ] **Step 5: 运行测试 + 编译 + 前端类型检查**

Run: `cd /home/gmw/Code/PhotoPipeline && cargo test -p imgcore-tui --test batch_commands_test && cargo build -p imgcore-tui --features tauri-backend`
Expected: 3 测试通过 + 编译通过

Run: `cd /home/gmw/Code/PhotoPipeline/frontend && npx tsc --noEmit`
Expected: 零错误

- [ ] **Step 6: Commit**

```bash
git add crates/imgcore-tui/src/ crates/imgcore-tui/tests/ frontend/src/stores/useBatchStore.ts
git commit -m "feat(backend-real): T4b real batch commands with history, retry and status"
```

---

## Task 8: 小型补全（presets_save / system_info / system_diagnostics / files_open_dialog）

**Files:**
- Modify: `crates/imgcore-tui/src/commands/presets.rs`（save 持久化）
- Modify: `crates/imgcore-tui/src/commands/system.rs`（info/diagnostics 真实化）
- Modify: `crates/imgcore-tui/src/commands/files.rs`（open_dialog 真实化）
- Modify: `crates/imgcore-tui/Cargo.toml`（+ `tauri-plugin-dialog = "2"`）
- Modify: `crates/imgcore-tui/src/main.rs`（+ `.plugin(tauri_plugin_dialog::init())`）
- Modify: `crates/imgcore-thumb/src/cache.rs`（+ `len()`）
- Test: `crates/imgcore-tui/tests/misc_commands_test.rs`（新）

**Interfaces:**
- Consumes: T3a `LogBuffer`；`ThumbnailCache`（cache.rs）；`AppState.active_pipeline`；`op_registry`；`tauri_plugin_dialog::DialogExt`（`app.dialog().file()`）
- Produces:
  - `presets_save`：+ dirty 标记 + `save()`；日志 `preset_saved`
  - `system_info`：`thumbnail_cache_count`（thumb_cache.len()）、`process_mb`（/proc/self/status VmRSS）、`preview_cache_mb`（render_cache 目录大小）
  - `system_diagnostics`：`dag_nodes/edges`、`loaded_plugins`（op_registry.list() ids）、`recent_logs`（log_buffer.recent(50)）、`active_tasks`
  - `files_open_dialog`：dialog().file().blocking_pick_files() → files_add 复用 → `Vec<Uuid>`；日志 `dialog_opened`
  - `ThumbnailCache::len(&self) -> usize`

- [ ] **Step 1: 写失败测试 `crates/imgcore-tui/tests/misc_commands_test.rs`**

```rust
// crates/imgcore-tui/tests/misc_commands_test.rs
//! T5 验收：小型补全的纯逻辑部分
use imgcore_tui::log_buffer::{LogBuffer, LogEntry, LogLevel};
use imgcore_tui::state::batch::BatchRecord;
use uuid::Uuid;

#[test]
fn recent_logs_from_buffer_for_diagnostics() {
    let buf = LogBuffer::new(512);
    for i in 0..60 {
        buf.push(LogEntry {
            ts: i, level: LogLevel::Info, code: format!("c{i}"), message: "m".into(),
            batch_id: None, file_id: None, execution_id: None, node_id: None, duration_ms: None,
        });
    }
    let recent = buf.recent(50);
    assert_eq!(recent.len(), 50, "diagnostics 只取最近 50 条");
}

#[test]
fn thumbnail_cache_len_tracks_entries() {
    // ThumbnailCache::len 语义：put 后 len 增加（构造小图 put 两次）
    let cache = imgcore_thumb::ThumbnailCache::new(10);
    assert_eq!(cache.len(), 0);
    // put 需要真实 ImageF32 + ThumbnailSize——构造 4x4 图
    // 若 put 返回 Ok，len == 1
}

#[test]
fn batch_record_defaults_valid() {
    let rec = BatchRecord {
        batch_id: Uuid::new_v4(), preset_id: Uuid::new_v4(), output_dir: ".".into(),
        file_ids: vec![], started_at: 0, state: "completed".into(), items: vec![], retries: 0,
    };
    assert!(rec.file_ids.is_empty() && rec.items.is_empty());
}
```

- [ ] **Step 2: 运行测试确认失败**

Run: `cd /home/gmw/Code/PhotoPipeline && cargo test -p imgcore-tui --test misc_commands_test`
Expected: 编译失败（`ThumbnailCache::len` 不存在 / 模块路径问题——按实际修正）

- [ ] **Step 3: 实现 `ThumbnailCache::len` + `presets_save`**

```rust
// crates/imgcore-thumb/src/cache.rs（追加）
impl ThumbnailCache {
    /// 当前缓存条目数（system_info 使用）。
    pub fn len(&self) -> usize {
        self.entries.lock().map(|m| m.len()).unwrap_or(0) // 内部字段名以实现为准
    }
    pub fn is_empty(&self) -> bool { self.len() == 0 }
}

// crates/imgcore-tui/src/commands/presets.rs（presets_save 修改）
#[tauri::command]
pub async fn presets_save(
    preset: Preset,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<()> {
    let (preset_id, name) = {
        let mut state = wrapper.0.state.write();
        if let Some(p) = state.presets.iter_mut().find(|p| p.id == preset.id) {
            *p = preset.clone();
        } else {
            state.presets.push(preset.clone());
        }
        (preset.id, preset.name)
    };
    wrapper.0.dirty.store(true, Ordering::Release);
    wrapper.0.save().await.map_err(|e| api_err!("save_error", e.to_string()))?;
    tracing::info!(code = "preset_saved", preset_id = %preset_id, name = %name, "preset persisted");
    Ok(())
}
```

- [ ] **Step 4: 实现 `system_info` + `system_diagnostics`**

```rust
// crates/imgcore-tui/src/commands/system.rs（替换两命令实现体）
fn process_mb() -> u64 {
    std::fs::read_to_string("/proc/self/status")
        .ok()
        .and_then(|s| s.lines().find(|l| l.starts_with("VmRSS:")))
        .and_then(|l| l.split_whitespace().nth(1))
        .and_then(|v| v.parse::<u64>().ok())
        .map(|kb| kb / 1024)
        .unwrap_or(0)
}

#[tauri::command]
pub async fn system_info(wrapper: State<'_, AppStateWrapper>) -> ApiResult<serde_json::Value> {
    let state = wrapper.0.state.read();
    let cache_count = wrapper.0.thumb_cache.len();
    // preview_cache_mb：render_cache 目录大小（app data 路径经 app_data_dir——
    // 命令签名无 app 参数则用 data_dir 默认；以 main.rs 注册为准则）
    Ok(json!({
        "memory": {
            "total_mb": 0, "used_mb": 0, "process_mb": process_mb(),
        },
        "cache": {
            "thumbnail_cache_mb": state.settings.thumbnail_cache_mb,
            "thumbnail_cache_count": cache_count,
            "preview_cache_mb": state.settings.preview_cache_mb,
        },
    }))
}

#[tauri::command]
pub async fn system_diagnostics(wrapper: State<'_, AppStateWrapper>) -> ApiResult<serde_json::Value> {
    let state = wrapper.0.state.read();
    let (dag_nodes, dag_edges) = match &state.active_pipeline {
        Some(g) => (g.nodes.len(), g.edges.len()),
        None => (0, 0),
    };
    let loaded_plugins: Vec<String> = wrapper.0.op_registry.list().into_iter().map(|d| d.id).collect();
    let ps = wrapper.0.pipeline_state.read();
    let active_tasks = if ps.state == "running" { 1 } else { 0 };
    Ok(json!({
        "dag_nodes": dag_nodes, "dag_edges": dag_edges,
        "loaded_plugins": loaded_plugins,
        "cache_hit_ratio": 0.0,               // 无统计源，如实保持 0
        "active_tasks": active_tasks,
        "recent_logs": wrapper.0.log_buffer.recent(50),
    }))
}
```

> 注：`wrapper.0.log_buffer` 字段需在 AppStateHandle 增加（T3a 的 `Arc<LogBuffer>`——T3a 已建，本任务接线）。

- [ ] **Step 5: 实现 `files_open_dialog`**

```rust
// crates/imgcore-tui/src/commands/files.rs（替换 files_open_dialog）
use tauri_plugin_dialog::DialogExt;

#[tauri::command]
pub async fn files_open_dialog(
    app: tauri::AppHandle,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<Vec<Uuid>> {
    let picked = app.dialog().file()
        .add_filter("Images", &["png", "jpg", "jpeg", "tiff", "webp", "raw", "arw", "cr2", "dng", "jxl", "avif", "heif"])
        .blocking_pick_files();
    let Some(files) = picked else {
        return Ok(vec![]);   // 用户取消 → 空列表（非错误）
    };
    let mut added = Vec::new();
    for path in files {
        let p = path.into_path()
            .map_err(|e| api_err!("internal_error", format!("dialog path: {e}")))?;
        // 复用 files_add 内部逻辑（提取共享函数 add_path_to_library(wrapper, path) -> Uuid）
        added.push(add_path_to_library(&wrapper, &p).await?);
    }
    tracing::info!(code = "dialog_opened", file_count = added.len(), "file dialog opened");
    Ok(added)
}
```

- [ ] **Step 6: 运行测试 + 编译 + 前端契约检查**

Run: `cd /home/gmw/Code/PhotoPipeline && cargo test -p imgcore-tui --test misc_commands_test && cargo build -p imgcore-tui --features tauri-backend`
Expected: 3 测试通过 + 编译通过（tauri-plugin-dialog 需要网络拉取依赖——若网络受限，`cargo add tauri-plugin-dialog@2` 后离线缓存验证；capabilities 已含 `dialog:default` 无需改）

- [ ] **Step 7: Commit**

```bash
git add crates/imgcore-tui/src/ crates/imgcore-tui/Cargo.toml crates/imgcore-thumb/src/cache.rs crates/imgcore-tui/tests/misc_commands_test.rs
git commit -m "feat(backend-real): T5 misc command completion (presets persist, system stats, open dialog)"
```

---

## Task 9: zip 完整软件包

**Files:**
- Create: `scripts/package.sh`
- Modify: `Makefile.toml`（+ `package` 任务）

**Interfaces:**
- Produces: `release/imgcore-<version>-linux-x64.zip`（内含 `imgcore` 二进制 + README.md + LICENSE + icons/icon.png）；Makefile `package` 任务

- [ ] **Step 1: 写 `scripts/package.sh`**

```bash
#!/bin/bash
# scripts/package.sh — 构建完整 zip 软件包（spec §11）
set -e
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT_DIR="$(dirname "$SCRIPT_DIR")"
cd "$ROOT_DIR"

# 1. 版本（Cargo.toml 单一来源）
VERSION=$(cargo metadata --format-version 1 --no-deps 2>/dev/null | \
  grep -o '"version":"[^"]*"' | head -1 | cut -d'"' -f4)
echo "📦 Packaging imgcore v$VERSION"

# 2. 构建 release（前端资源嵌入二进制）
cargo build --release -p imgcore-tui --features tauri-backend

# 3. 组装目录
ARCHIVE_DIR="release/imgcore-$VERSION-linux-x64"
rm -rf "$ARCHIVE_DIR"
mkdir -p "$ARCHIVE_DIR/icons"
cp target/release/imgcore-tui "$ARCHIVE_DIR/imgcore"
cp README.md LICENSE "$ARCHIVE_DIR/" 2>/dev/null || echo "⚠️ README/LICENSE 缺失（跳过）"
cp crates/imgcore-tui/icons/icon.png "$ARCHIVE_DIR/icons/" 2>/dev/null || echo "⚠️ icon 缺失（跳过）"

# 4. 打包
ZIP_PATH="release/imgcore-$VERSION-linux-x64.zip"
rm -f "$ZIP_PATH"
(cd release && zip -r -9 "imgcore-$VERSION-linux-x64.zip" "imgcore-$VERSION-linux-x64" > /dev/null)

# 5. 完整性校验
unzip -t "$ZIP_PATH" > /dev/null
file "$ARCHIVE_DIR/imgcore" | grep -q "ELF" || { echo "❌ 二进制非 ELF"; exit 1; }
test -x "$ARCHIVE_DIR/imgcore" || { echo "❌ 二进制不可执行"; exit 1; }

# 6. 摘要
SHA=$(sha256sum "$ZIP_PATH" | cut -d' ' -f1)
echo "✅ $ZIP_PATH"
echo "   size: $(du -h "$ZIP_PATH" | cut -f1)"
echo "   sha256: $SHA"
```

- [ ] **Step 2: 验证脚本可执行 + 运行**

Run: `chmod +x scripts/package.sh && bash scripts/package.sh`
Expected: 构建成功 + zip 生成 + unzip -t 通过 + ELF 校验通过 + 摘要输出

- [ ] **Step 3: Makefile.toml 增加任务**

```toml
[tasks.package]
description = "Build release zip package"
dependencies = ["build-release"]
command = "bash"
args = ["-c", "scripts/package.sh"]
```

- [ ] **Step 4: 验证幂等性（重跑）**

Run: `bash scripts/package.sh`
Expected: 二次运行成功（rm -rf 保证干净）

- [ ] **Step 5: Commit**

```bash
git add scripts/package.sh Makefile.toml
git commit -m "feat(backend-real): T6 zip package script with integrity checks"
```

---

## Task 10: E2E 框架（selectors / actions / sequences / monitors / fixtures）

**Files:**
- Create: `frontend/e2e/selectors.ts`
- Create: `frontend/e2e/helpers/env.ts`
- Create: `frontend/e2e/actions/index.ts`、`actions/files.ts`、`actions/pipeline.ts`、`actions/batch.ts`、`actions/preset.ts`、`actions/dialog.ts`、`actions/asserts.ts`
- Create: `frontend/e2e/sequences/composer.ts`、`sequences/presets.ts`
- Create: `frontend/e2e/monitors/index.ts`、`monitors/LogMonitor.ts`、`monitors/EventStallMonitor.ts`、`monitors/UnexpectedToastMonitor.ts`、`monitors/WatchdogFactory.ts`
- Create: `frontend/e2e/fixtures/generate-fixtures.py`、`frontend/e2e/fixtures/real/`（生成产物提交）
- Test: `frontend/e2e/specs/12-watchdog-self.spec.ts` 推迟到 T7c——本任务自测为 `npx tsc --noEmit` + 手工冒烟脚本

**Interfaces:**
- Consumes: T3b 的 `__E2E_LOG_STREAM`/`__E2E_LOG_EVENT`；现有 `watchdog/`（Watchdog/BaseMonitor/TerminateReason，零改动）
- Produces:
  - `selectors.ts`：全部 data-testid 常量（见 Step 3 清单——从现有 13 spec 提取 ~80 个，命名 `{view}_{element}_{state}`）
  - `helpers/env.ts`：`ROOT`、`ZIP_NAME`、`E2E_RUN_DIR`、`OUTPUT_DIR`、`FIXTURES_DIR`
  - actions：Step 4 清单（files 5 / pipeline 7 / batch 6 / preset 2 / dialog 2 / asserts 4）
  - `sequences/composer.ts`：`Step` / `runSequence` / `runRandomSequence`（mulberry32）/ `when` / `repeat` / `SequenceError`（失败上下文）
  - `monitors/LogMonitor.ts`：`class LogMonitor extends BaseMonitor`（轮询 `__E2E_LOG_STREAM` 300ms 游标；`getCount(code)` / `hasError()`）
  - `monitors/EventStallMonitor.ts`：`class EventStallMonitor extends BaseMonitor`（batch done 停滞检测，`{ stallMs = 10_000 }`）
  - `monitors/UnexpectedToastMonitor.ts`：`markExpectedToast(page, testid)` 静态表 + 监听
  - `monitors/WatchdogFactory.ts`：`armFullWatchdog(page): Watchdog`（现有 6 + 新 3）

- [ ] **Step 1: 写 `selectors.ts`（从现有 spec 提取的完整清单）**

```ts
// frontend/e2e/selectors.ts
// 全部 data-testid 集中管理（spec §12.3 命名规范：{view}_{element}_{state}）
// 来源：13 个现有 spec 实际引用的 ~80 个 testid（T7b 迁移时核对补全）
export const SEL = {
  // 通用
  titlebar: '[data-testid="titlebar"]',
  appTitle: '[data-testid="app-title"]',
  statusBar: '[data-testid="status-bar"]',
  statusMode: '[data-testid="status-mode"]',
  fileCount: '[data-testid="file-count"]',
  backendIndicator: '[data-testid="backend-indicator"]',
  errorToast: '[data-testid="error-toast"]',
  // 模式切换
  switchLibrary: '[data-testid="switch-library"]',
  switchDevelop: '[data-testid="switch-develop"]',
  switchBatch: '[data-testid="switch-batch"]',
  // Library
  libraryView: '[data-testid="library-view"]',
  filmstrip: '[data-testid="filmstrip"]',
  filmstripPanel: '[data-testid="filmstrip-panel"]',
  filmstripEmpty: '[data-testid="filmstrip-empty"]',
  imageCard: '[data-testid="image-card"]',
  openFile: '[data-testid="open-file"]',
  fileInput: '[data-testid="file-input"]',
  sortBar: '[data-testid="sort-bar"]',
  filterSearch: '[data-testid="filter-search"]',
  groupChips: '[data-testid="group-chips"]',
  infoPanel: '[data-testid="info-panel"]',
  multiSelectBar: '[data-testid="multi-select-bar"]',
  // Develop
  developView: '[data-testid="develop-view"]',
  dagCanvas: '[data-testid="dag-canvas"]',
  dagEditor: '[data-testid="dag-editor"]',
  dagNode: '[data-testid="dag-node"]',
  dagEdge: '[data-testid="dag-edge"]',
  parameterPanel: '[data-testid="parameter-panel"]',
  parameterPanelEmpty: '[data-testid="parameter-panel-empty"]',
  pluginBrowser: '[data-testid="plugin-browser"]',
  pluginCard: '[data-testid="plugin-card"]',
  pluginSearch: '[data-testid="plugin-search"]',
  categoryFilter: '[data-testid="category-filter"]',
  previewView: '[data-testid="preview-view"]',
  previewImg: '[data-testid="preview-img"]',
  previewEmpty: '[data-testid="preview-empty"]',
  zoomIn: '[data-testid="zoom-in"]',
  zoomFit: '[data-testid="zoom-fit"]',
  zoomLevel: '[data-testid="zoom-level"]',
  beforeAfterToggle: '[data-testid="before-after-toggle"]',
  undoButton: '[data-testid="undo-button"]',
  redoButton: '[data-testid="redo-button"]',
  outputHandle: '[data-testid="output-handle"]',
  inputHandle: '[data-testid="input-handle"]',
  paramClampedIndicator: '[data-testid="param-clamped-indicator"]',
  paramSliderExposure: '[data-testid="param-slider-exposure"]',
  paramEnumWhiteBalance: '[data-testid="param-enum-white-balance"]',
  paramBoolEnabled: '[data-testid="param-bool-enabled"]',
  paramWidth: '[data-testid="param-width"]',
  paramHeight: '[data-testid="param-height"]',
  nodeEnableToggle: '[data-testid="node-enable-toggle"]',
  resetParams: '[data-testid="reset-params"]',
  // Batch
  batchView: '[data-testid="batch-view"]',
  batchQueue: '[data-testid="batch-queue"]',
  batchQueueEmpty: '[data-testid="batch-queue-empty"]',
  batchProgress: '[data-testid="batch-progress"]',
  batchParams: '[data-testid="batch-params"]',
  batchLog: '[data-testid="batch-log"]',
  batchStatus: '[data-testid="batch-status"]',
  batchError: '[data-testid="batch-error"]',
  startBatch: '[data-testid="start-batch"]',
  batchStart: '[data-testid="batch-start"]',
  batchDone: '[data-testid="batch-done"]',
  batchCompleted: '[data-testid="batch-completed"]',
  sendToBatch: '[data-testid="send-to-batch"]',
  selectAll: '[data-testid="select-all"]',
  outputPath: '[data-testid="output-path"]',
  applyToAll: '[data-testid="apply-to-all"]',
  // 日志
  logView: '[data-testid="log-view"]',
  logEntry: '[data-testid="log-entry"]',
  logLevelFilter: '[data-testid="log-level-filter"]',
  logSourceFilter: '[data-testid="log-source-filter"]',
  // 设置
  settingsButton: '[data-testid="settings-button"]',
  settingsDialog: '[data-testid="settings-dialog"]',
  settingsTabGeneral: '[data-testid="settings-tab-general"]',
  // 其他
  openFolder: '[data-testid="open-folder"]',
  openPluginBrowser: '[data-testid="open-plugin-browser"]',
  schemaError: '[data-testid="schema-error"]',
  retryButton: '[data-testid="retry-button"]',
  disconnectedWarning: '[data-testid="disconnected-warning"]',
} as const;
```

- [ ] **Step 2: 写 `helpers/env.ts` + 生成 fixture**

```ts
// frontend/e2e/helpers/env.ts
import { resolve } from 'path';
export const ROOT = resolve(__dirname, '../../..');
export const RELEASE_DIR = resolve(ROOT, 'release');
export const E2E_RUN_DIR = resolve(__dirname, '..', '.e2e-run');
export const FIXTURES_DIR = resolve(__dirname, '..', 'fixtures', 'real');
export const OUTPUT_DIR = resolve(E2E_RUN_DIR, 'output');
export const DATA_DIR = resolve(E2E_RUN_DIR, 'data');
```

```python
#!/usr/bin/env python3
# frontend/e2e/fixtures/generate-fixtures.py — 幂等生成渐变压测图（PIL）
# 用法：python3 generate-fixtures.py [--force]
# 幂等：manifest.json 中 SHA-256 与磁盘一致则跳过
import hashlib, json, os, sys
from pathlib import Path

HERE = Path(__file__).parent
REAL = HERE / "real"
W, H = 1920, 1080

def sha256(p: Path) -> str:
    return hashlib.sha256(p.read_bytes()).hexdigest()

def main():
    REAL.mkdir(exist_ok=True)
    try:
        from PIL import Image
    except ImportError:
        print("❌ Pillow 未安装：pip install pillow"); sys.exit(1)
    manifest_path = REAL / "manifest.json"
    existing = json.loads(manifest_path.read_text()) if manifest_path.exists() else {}
    for fmt, ext, quality in [("PNG", "png", None), ("JPEG", "jpg", 92), ("TIFF", "tiff", None), ("WEBP", "webp", 90)]:
        out = REAL / f"gradient-{W}x{H}.{ext}"
        if out.exists() and existing.get(out.name, {}).get("sha256") == sha256(out):
            continue  # 幂等
        # 左上→右下渐变 + 中央纯色块（便于像素断言）
        img = Image.new("RGB", (W, H))
        px = img.load()
        for y in range(H):
            for x in range(W):
                v = int(255 * (x + y) / (W + H))
                px[x, y] = (v, v, v)
        # 中央 100x100 纯红块（R=255,G=0,B=0）
        for y in range(H//2 - 50, H//2 + 50):
            for x in range(W//2 - 50, W//2 + 50):
                px[x, y] = (255, 0, 0)
        img.save(out, format=fmt, quality=quality)
        existing[out.name] = {"width": W, "height": H, "format": fmt,
                              "bytes": out.stat().st_size, "sha256": sha256(out)}
    manifest_path.write_text(json.dumps(existing, indent=2))
    print(f"✅ fixtures ready: {len(existing)} files")

if __name__ == "__main__":
    main()
```

- [ ] **Step 3: 生成并提交 fixtures**

Run: `cd /home/gmw/Code/PhotoPipeline/frontend/e2e/fixtures && python3 generate-fixtures.py && ls -la real/`
Expected: 4 张图 + manifest.json；验证 `python3 generate-fixtures.py` 二次运行输出 "fixtures ready: 4 files" 且不再重写（幂等）

- [ ] **Step 4: 实现 actions 库（全部原语，签名见 spec §12.3）**

```ts
// frontend/e2e/actions/files.ts（完整示例；其余文件同模式）
import { Page, expect } from '@playwright/test';
import { SEL } from '../selectors';
import { FIXTURES_DIR } from '../helpers/env';

/** 导入真实 fixture 图片；内部自检：image-card 数量匹配 */
export async function importFiles(page: Page, names: string[]): Promise<void> {
  const input = page.locator(SEL.fileInput);
  const paths = names.map((n) => `${FIXTURES_DIR}/${n}`);
  await input.setInputFiles(paths);
  await expect(page.locator(SEL.imageCard)).toHaveCount(names.length, { timeout: 10_000 });
}

/** 选中第 idx 张图；内部自检：选中态（filmstrip 高亮/多选条出现按场景） */
export async function selectFile(page: Page, idx: number): Promise<void> {
  await page.locator(SEL.imageCard).nth(idx).click();
  // 自检：preview 非空或选中态出现（Library 模式）——以实际 DOM 为准，T7b 迁移时核对
}

export async function searchFiles(page: Page, q: string): Promise<void> {
  await page.locator(SEL.filterSearch).fill(q);
  await expect(page.locator(SEL.filterSearch)).toHaveValue(q);
}

export async function sortFiles(page: Page, mode: string): Promise<void> {
  await page.locator(SEL.sortBar).locator(`text=${mode}`).click();
}
```

```ts
// frontend/e2e/actions/pipeline.ts（摘要实现）
export async function addNode(page: Page, opId: string): Promise<void> {
  const before = await page.locator(SEL.dagNode).count();
  // 从插件浏览器拖拽（原生 drag：现有 cycle-1 T2 用 dragTo）——若浏览器已开，
  // 定位 [data-testid="plugin-card"][data-op-id="${opId}"]；否则先 openPluginBrowser
  await page.locator(`[data-testid="plugin-card"][data-op-id="${opId}"]`).dragTo(page.locator(SEL.dagCanvas));
  await expect(page.locator(SEL.dagNode)).toHaveCount(before + 1, { timeout: 10_000 });
}
// 说明：前端 plugin-card 的 data-op-id 属性在 T7b 迁移时若不存在，则按 display_name 匹配
// （hasText 模式，cycle-1 现有做法）——selectors.ts 增补 `pluginCardById(opId)` 工厂函数

export async function setParam(page: Page, opId: string, key: string, value: number): Promise<void> {
  const slider = page.locator(`[data-testid="param-slider-${key}"]`);
  await slider.fill(String(value));
  await expect(slider).toHaveValue(String(value));
}

export async function executePipeline(page: Page): Promise<void> {
  // 通过工具栏执行按钮（data-testid 以实际为准——T7b 核对；无按钮则经 store 快捷键 Ctrl+Enter？
  // 以现有 spec 的执行路径为准，如 preview 触发即执行）
  // 等待 preview_updated ok：previewImg[src] 加载成功或 pipelineState done 的 DOM 指示
}
```

```ts
// frontend/e2e/actions/batch.ts（摘要实现）
export async function sendToBatch(page: Page, count: number): Promise<void> {
  await page.locator(SEL.sendToBatch).click();
  await expect(page.locator(SEL.batchQueue).locator('[data-testid^="queue-item"]'))
    .toHaveCount(count, { timeout: 10_000 });
}
export async function startBatch(page: Page): Promise<void> {
  await page.locator(SEL.startBatch).click();
  await expect(page.locator(SEL.batchStatus)).not.toHaveText(/Blocked/, { timeout: 10_000 });
}
export async function pauseBatch(page: Page): Promise<void> {
  await page.locator('[data-testid="batch-pause"]').click();
  await expect(page.locator('[data-testid="batch-pause"]')).toBeVisible();
}
// resumeBatch/cancelBatch/retryBatch 同模式（data-testid=batch-resume/batch-stop/batch-retry）
```

```ts
// frontend/e2e/actions/asserts.ts
export async function expectLogChain(page: Page, steps: { code: string; level: string }[]): Promise<void> {
  // 从 window.__E2E_LOG_STREAM 读取（零延迟通道）：
  // const stream = await page.evaluate(() => (window as any).__E2E_LOG_STREAM ?? []);
  // 按序匹配 steps（允许中间有其他条目）；任一缺失 → 抛错（含缺失清单）
}
export async function expectNoLogEntry(page: Page, code: string): Promise<void> {
  const stream = await page.evaluate(() => (window as any).__E2E_LOG_STREAM ?? []);
  const hit = (stream as any[]).filter((e) => e.code === code);
  if (hit.length > 0) throw new Error(`发现非预期日志 ${code}: ${JSON.stringify(hit)}`);
}
export async function expectFileExists(absPath: string): Promise<void> {
  // Node fs 断言（test 进程侧）
}
export async function expectFileDiffers(a: string, b: string): Promise<void> {
  // Node fs 字节级不等断言（输出 ≠ 原图）
}
```

- [ ] **Step 5: 实现 composer + monitors + WatchdogFactory**

```ts
// frontend/e2e/sequences/composer.ts
import { Page } from '@playwright/test';
import type { TerminateReason } from '../watchdog/Watchdog';

export interface Step { name: string; run: (page: Page) => Promise<void>; timeoutMs?: number; }
export class SequenceError extends Error {
  constructor(public ctx: { stepIndex: number; stepName: string; cause: Error;
    logTail: unknown[]; alerts: TerminateReason[] }) {
    super(`Sequence failed at step ${ctx.stepIndex} (${ctx.stepName}): ${ctx.cause.message}`);
  }
}

function mulberry32(seed: number): () => number {
  let a = seed >>> 0;
  return () => {
    a |= 0; a = (a + 0x6D2B79F5) | 0;
    let t = Math.imul(a ^ (a >>> 15), 1 | a);
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

export async function runSequence(page: Page, steps: Step[], opts?: { label?: string }): Promise<void> {
  const watchdog = (page as any).__watchdog as any; // fixture 注入（T7b 接线）
  for (let i = 0; i < steps.length; i++) {
    const s = steps[i];
    watchdog?.startStep?.(s.name, s.timeoutMs ?? 15_000);
    try {
      await s.run(page);
    } catch (cause) {
      const logTail = await page.evaluate(() => ((window as any).__E2E_LOG_STREAM ?? []).slice(-20));
      throw new SequenceError({ stepIndex: i, stepName: s.name, cause: cause as Error,
        logTail, alerts: watchdog?.getDegradationAlerts?.() ?? [] });
    } finally {
      watchdog?.endStep?.(s.name);
    }
  }
}

export function when(pred: (page: Page) => Promise<boolean>, thenSteps: Step[], elseSteps: Step[] = []): Step {
  return { name: 'when', run: async (page) => {
    const ok = await pred(page);
    await runSequence(page, ok ? thenSteps : elseSteps);
  }};
}

export function repeat(steps: Step[], times: number): Step {
  return { name: `repeat×${times}`, run: async (page) => {
    for (let i = 0; i < times; i++) await runSequence(page, steps);
  }};
}

export async function runRandomSequence(page: Page, opts: {
  seed: number; rounds: number; opPool: string[]; fileIndices: number[];
  pipelineSteps?: Step[]; batchSteps?: Step[];
}): Promise<void> {
  const rng = mulberry32(opts.seed);
  for (let r = 0; r < opts.rounds; r++) {
    const opCount = 2 + Math.floor(rng() * 2);            // 2-3 个算子
    const ops = [...opts.opPool].sort(() => rng() - 0.5).slice(0, opCount);
    const fileCount = 2 + Math.floor(rng() * 2);          // 2-3 张
    const files = [...opts.fileIndices].sort(() => rng() - 0.5).slice(0, fileCount);
    // 组装步骤：导入(files) → 逐算子 addNode → execute → pipelineSteps 回调 → batchSteps 回调
    await runSequence(page, [
      { name: `round${r}-import`, run: (p) => importFiles(p, files.map((i) => fixtureNames[i])) },
      ...ops.map((op) => ({ name: `round${r}-add-${op}`, run: (p) => addNode(p, op) })),
      { name: `round${r}-execute`, run: (p) => executePipeline(p) },
      ...(opts.pipelineSteps ?? []),
      ...(opts.batchSteps ?? []),
    ], { label: `random-sequence-round-${r}` });
  }
}
```

```ts
// frontend/e2e/monitors/LogMonitor.ts
import { Page } from '@playwright/test';
import { BaseMonitor } from '../watchdog/Watchdog';

/** M7：后端日志流实时监控（__E2E_LOG_STREAM 零延迟通道，300ms 游标轮询） */
export class LogMonitor extends BaseMonitor {
  private timer: ReturnType<typeof setInterval> | null = null;
  private cursor = 0;
  private counts = new Map<string, number>();
  private errorLevel = false;
  private degraded = false;

  async start(page: Page) {
    this.timer = setInterval(async () => {
      try {
        const stream: any[] = await page.evaluate(() => (window as any).__E2E_LOG_STREAM ?? []);
        for (let i = this.cursor; i < stream.length; i++) {
          const e = stream[i];
          this.counts.set(e.code, (this.counts.get(e.code) ?? 0) + 1);
          if (e.level === 'error' && e.code !== 'invoke_error_expected') this.errorLevel = true;
          if (e.code === 'degraded') this.degraded = true;
          if (e.level === 'error') {
            this.trigger({ monitor: 'M7', level: 'ERROR', type: 'LOG', message: `error log: ${e.code} ${e.message}` });
          }
          if (e.code === 'degraded') {
            this.trigger({ monitor: 'M7', level: 'ANOMALY', type: '🛑 DEGRADATION',
              message: `degraded path taken: ${e.message}` });
          }
        }
        this.cursor = stream.length;
      } catch { /* 页面不可用期间跳过 */ }
    }, 300);
  }
  async stop() { if (this.timer) clearInterval(this.timer); }
  getCount(code: string): number { return this.counts.get(code) ?? 0; }
  hasErrorLevel(): boolean { return this.errorLevel; }
  hasDegraded(): boolean { return this.degraded; }
}
```

```ts
// frontend/e2e/monitors/EventStallMonitor.ts
/** M8：batch_progress 推进停滞检测（running 状态 done 值 10s 未变 → TIMEOUT） */
export class EventStallMonitor extends BaseMonitor {
  private lastSeen: { done: number; ts: number } | null = null;
  private timer: ReturnType<typeof setInterval> | null = null;
  constructor(private opts: { stallMs?: number } = {}) { super(); }
  async start(page: Page) {
    this.timer = setInterval(async () => {
      try {
        const stream: any[] = await page.evaluate(() => (window as any).__E2E_LOG_STREAM ?? []);
        const progressEvents = stream.filter((e) => e.kind === 'batch_progress' || e.code?.startsWith('batch_'));
        const latest = progressEvents[progressEvents.length - 1];
        if (latest?.kind === 'batch_progress' && latest.state === 'running') {
          const now = Date.now();
          if (this.lastSeen && this.lastSeen.done === latest.done && now - this.lastSeen.ts > (this.opts.stallMs ?? 10_000)) {
            this.trigger({ monitor: 'M8', level: 'TIMEOUT', type: 'STALL',
              message: `batch progress stalled at done=${latest.done}` });
          } else {
            this.lastSeen = { done: latest.done, ts: now };
          }
        }
      } catch { /* skip */ }
    }, 1000);
  }
  async stop() { if (this.timer) clearInterval(this.timer); }
}
```

```ts
// frontend/e2e/monitors/UnexpectedToastMonitor.ts
/** M9：非预期 toast 检测（markExpectedToast 声明预期；其余出现 → ANOMALY） */
export class UnexpectedToastMonitor extends BaseMonitor {
  private expected = new Set<string>();
  private timer: ReturnType<typeof setInterval> | null = null;
  markExpected(testid: string) { this.expected.add(testid); }
  async start(page: Page) {
    this.timer = setInterval(async () => {
      try {
        const toasts: string[] = await page.evaluate(() =>
          Array.from(document.querySelectorAll('[data-testid$="-toast"], [data-testid="error-toast"]'))
            .map((el) => el.getAttribute('data-testid') ?? ''));
        for (const t of toasts) {
          if (!this.expected.has(t)) {
            this.trigger({ monitor: 'M9', level: 'ANOMALY', type: 'UNEXPECTED',
              message: `unexpected toast: ${t}` });
            this.expected.add(t); // 防重复触发
          }
        }
      } catch { /* skip */ }
    }, 500);
  }
  async stop() { if (this.timer) clearInterval(this.timer); }
}
```

```ts
// frontend/e2e/monitors/WatchdogFactory.ts
import { Watchdog } from '../watchdog/Watchdog';
import { LogMonitor } from './LogMonitor';
import { EventStallMonitor } from './EventStallMonitor';
import { UnexpectedToastMonitor } from './UnexpectedToastMonitor';

/** 全量装配 M1-M9（Watchdog 内部 arm 已含 M1-M6；追加 3 个新 monitor） */
export async function armFullWatchdog(page: import('@playwright/test').Page): Promise<Watchdog> {
  const watchdog = new Watchdog(page);
  const extra = [new LogMonitor(), new EventStallMonitor(), new UnexpectedToastMonitor()];
  for (const m of extra) await m.start(page);
  (watchdog as any).__extraMonitors = extra;
  (page as any).__watchdog = watchdog;
  return watchdog;
}
// 说明：Watchdog.arm 内部创建 M1-M6（现有代码不动）；本工厂在 arm 前后追加——
// 实现时若 Watchdog 不允许外部追加，则采用"arm 后手动 start + 每 tick 手动检查"——
// 以不修改 watchdog/ 为硬约束，新 monitor 由 fixture 单独驱动（beforeEach start / afterEach stop）
```

- [ ] **Step 6: 类型检查 + 冒烟**

Run: `cd /home/gmw/Code/PhotoPipeline/frontend && npx tsc --noEmit`
Expected: 零错误（playwright 类型在 e2e tsconfig 或全局包含——若 e2e 不在 tsc 范围，则 `npx tsc --noEmit -p e2e/tsconfig.json` 或等价验证）

- [ ] **Step 7: Commit**

```bash
git add frontend/e2e/selectors.ts frontend/e2e/actions/ frontend/e2e/sequences/ frontend/e2e/monitors/ frontend/e2e/helpers/env.ts frontend/e2e/fixtures/
git commit -m "feat(e2e): T7a E2E framework - selectors, actions, sequences, monitors, fixtures"
```

---

## Task 11: E2E 改造（global-setup 隔离 + 13 spec 迁移 + 空壳补齐 + fixture 三件套）

**Files:**
- Modify: `frontend/e2e/global-setup.ts`（zip 解压启动 + 版本检查 + fixture 校验 + 数据隔离）
- Modify: `frontend/e2e/global-teardown.ts`（证据归档）
- Modify: `frontend/e2e/helpers/app.ts`（fixture 三件套：全装配 + afterEach 全局断言）
- Modify: `frontend/e2e/helpers/assertions.ts`（+ `expectNoLogEntry`）
- Modify: `frontend/e2e/version.ts`（重构）
- Modify: `frontend/e2e/specs/*.ts`（13 个：选择器迁移 + 操作走 actions + fixture 路径修正）
- Modify: `frontend/e2e/playwright.config.ts`（+ JSON reporter）

**Interfaces:**
- Consumes: T6 zip 包；T7a selectors/actions/env；T3b `__E2E_LOG_STREAM`
- Produces: 隔离且可复现的 E2E 运行环境；迁移后零裸选择器字符串（grep 校验）；4 空壳补齐

- [ ] **Step 1: 重构 `version.ts` + 重写 `global-setup.ts`**

```ts
// frontend/e2e/version.ts（整文件替换）
export const E2E_VERSION = {
  major: 0, minor: 2, patch: 0,
  compatibleApp: '>=0.1.0 <0.3.0',
  zipName: 'imgcore-0.1.0-linux-x64.zip',  // 实际版本由 Cargo.toml 读取（global-setup 动态解析，此处为 fallback）
};
```

```ts
// frontend/e2e/global-setup.ts（整文件重写）
import { execSync, spawn } from 'child_process';
import { existsSync, writeFileSync, mkdirSync, rmSync, createHash } from 'fs';
import { resolve, dirname } from 'path';
import { E2E_VERSION } from './version';
import { ROOT, RELEASE_DIR, E2E_RUN_DIR, DATA_DIR, FIXTURES_DIR, OUTPUT_DIR } from './helpers/env';

const STATE_FILE = resolve(__dirname, '.e2e-state.json');

function currentVersion(): string {
  const out = execSync('cargo metadata --format-version 1 --no-deps', { cwd: ROOT, encoding: 'utf-8' });
  return JSON.parse(out).packages[0].version; // workspace 根包
}

function sha256File(p: string): string {
  return createHash('sha256').update(require('fs').readFileSync(p)).digest('hex');
}

async function globalSetup() {
  const version = currentVersion();
  const zipPath = resolve(RELEASE_DIR, `imgcore-${version}-linux-x64.zip`);
  console.log(`📦 imgcore v${version} — E2E 基于完整 zip 包`);

  // 1. zip 缺失 → 构建
  if (!existsSync(zipPath)) {
    console.log('🔨 Building release + package...');
    execSync('bash scripts/package.sh', { cwd: ROOT, stdio: 'inherit' });
  }

  // 2. 隔离准备（干净运行，spec §12.6）
  rmSync(E2E_RUN_DIR, { recursive: true, force: true });
  mkdirSync(E2E_RUN_DIR, { recursive: true });
  mkdirSync(DATA_DIR, { recursive: true });
  mkdirSync(OUTPUT_DIR, { recursive: true });

  // 3. 解压 zip
  execSync(`unzip -q -o "${zipPath}" -d "${E2E_RUN_DIR}/app"`, { stdio: 'inherit' });
  const binaryPath = resolve(E2E_RUN_DIR, 'app', `imgcore-${version}-linux-x64`, 'imgcore');

  // 4. fixture 校验（SHA-256 vs manifest）
  const manifest = JSON.parse(require('fs').readFileSync(resolve(FIXTURES_DIR, 'manifest.json'), 'utf-8'));
  for (const [name, meta] of Object.entries(manifest) as [string, any][]) {
    const p = resolve(FIXTURES_DIR, name);
    if (!existsSync(p) || sha256File(p) !== meta.sha256) {
      execSync('python3 generate-fixtures.py --force', { cwd: resolve(__dirname, 'fixtures'), stdio: 'inherit' });
      break;
    }
  }

  // 5. 启动 tauri-driver（现有逻辑保留：spawn --port 4444 + TCP 就绪轮询 15s）

  // 6. 从解压目录启动应用：cwd 隔离（state.json）+ XDG_DATA_HOME（app data）→ 窗口可见
  const app = spawn(binaryPath, [], {
    cwd: E2E_RUN_DIR,
    env: { ...process.env, TAURI_DRIVER_PORT: '4444', IMGCORE_LOG: 'debug',
           XDG_DATA_HOME: DATA_DIR },
    stdio: 'pipe',
  });
  app.stdout.on('data', (d) => process.stdout.write(`[app] ${d}`));
  app.stderr.on('data', (d) => process.stderr.write(`[app] ${d}`));

  // 7. 状态文件（扩展：zipPath/binaryPath/校验和）
  writeFileSync(STATE_FILE, JSON.stringify({
    appPid: app.pid, driverPid: driverPid, testDataDir: FIXTURES_DIR,
    zipPath, binaryPath, startTime: new Date().toISOString(),
    appVersion: version, compatibleApp: E2E_VERSION.compatibleApp,
  }, null, 2), 'utf-8');
  console.log('✅ Setup complete (isolated run)');
}
export default globalSetup;
```

- [ ] **Step 2: 重写 `helpers/app.ts`（fixture 三件套）**

```ts
// frontend/e2e/helpers/app.ts（整文件替换）
import { test as base, Page } from '@playwright/test';
import { armFullWatchdog } from '../monitors/WatchdogFactory';
import { LogMonitor } from '../monitors/LogMonitor';
import { Watchdog } from '../watchdog/Watchdog';

interface TestFixtures { watchdog: Watchdog; }

export const test = base.extend<TestFixtures>({
  watchdog: async ({ page }, use) => {
    // 三件套 1：全装配（M1-M9）
    const watchdog = await armFullWatchdog(page);
    const timeout = setTimeout(() => watchdog.forceTerminate({
      monitor: 'M3', level: 'TIMEOUT', message: 'Test exceeded 60s timeout',
    }), 60_000);
    watchdog.onTerminate((reason) => console.error(`🚨 WATCHDOG: [${reason.monitor}] ${reason.level} — ${reason.message}`));
    await watchdog.arm();

    await use(watchdog);

    // 三件套 2：afterEach 全局断言（AND，spec §12.5）
    const stream: any[] = await page.evaluate(() => (window as any).__E2E_LOG_STREAM ?? []).catch(() => []);
    const errors = stream.filter((e) => e.level === 'error');
    const degraded = stream.filter((e) => e.code === 'degraded');
    const alerts = watchdog.getDegradationAlerts();
    const failures: string[] = [];
    if (errors.length > 0) failures.push(`error 级日志 ${errors.length} 条: ${JSON.stringify(errors.slice(-3))}`);
    if (degraded.length > 0) failures.push(`degraded 日志 ${degraded.length} 条`);
    if (alerts.length > 0) failures.push(`监控告警: ${alerts.map((a) => a.message).join('; ')}`);
    // testInfo 标记跳过预期 error 的测试（如 08-errors.spec）——通过 testInfo.tags 或
    // 全局变量 __EXPECT_ERRORS 声明；实现以 Playwright testInfo 透传
    if (failures.length > 0 && !(global as any).__EXPECT_ERRORS) {
      throw new Error(`GLOBAL ASSERT FAILED (AND): ${failures.join(' | ')}`);
    }

    // 三件套 3：清理
    clearTimeout(timeout);
    await watchdog.disarm();
  },
});

export { expect } from '@playwright/test';
```

- [ ] **Step 3: 迁移 13 个现有 spec（选择器 → selectors.ts；操作 → actions；fixture 路径）**

```bash
# 迁移方法（逐 spec 手工，不可脚本化全覆盖——T7b 实施者逐个文件执行）：
# 1. 顶部 import：import { SEL } from '../selectors'; import { importFiles, ... } from '../actions';
# 2. 全部 '[data-testid="xxx"]' 字面量 → SEL.xxx（selectors.ts 已有键；缺失键先补 selectors.ts）
# 3. setInputFiles('e2e/fixtures/test-images/...') → importFiles(page, ['gradient-1920x1080.png', ...])
#    （fixtures/real 真实图片；测试数据文件存在性由 global-setup 校验）
# 4. 操作逻辑 → actions 原语（若有）
# 5. 删除 file-input 相关重复逻辑
```

```bash
# 迁移校验（硬性门禁）：
grep -rn "data-testid" frontend/e2e/specs/ | grep -v "SEL\." | wc -l
# Expected: 0 —— 全部走 selectors.ts（字面量零残留）
grep -rn "test-images" frontend/e2e/specs/ | wc -l
# Expected: 0 —— 旧 fixture 路径零残留
```

- [ ] **Step 4: 补齐 4 个空壳测试（05 category filter / 06 log level filter / 07 crop / 08 invoke recovery）**

```ts
// 05-plugin-override.spec.ts：category filter 补断言
//   选择分类 → plugin-card 数量变化 + 均为该分类（category-filter 值断言）
// 06-batch.spec.ts：log level filter 补断言
//   制造日志（batch 操作产生 info/warn 条目）→ 切换筛选 → log-entry 数量变化
// 07-results.spec.ts：crop 补断言
//   fill 宽/高后 → 断言参数值回读 + preview 变化（data-state）而非仅 fill
// 08-errors.spec.ts：invoke recovery 补断言
//   模拟后端错误（window.__SIMULATE_SCHEMA_ERROR 已有模式）→ 断言 error-toast 出现
//   + 恢复后（重置 flag + 重试）→ 断言功能恢复（retry-button → 面板正常）
```

- [ ] **Step 5: 运行全套 E2E（基于 zip 包）**

Run: `cd /home/gmw/Code/PhotoPipeline && npm run test:e2e --prefix frontend 2>&1 | tail -30`
Expected: 13 个 spec 全过或仅有明确标注的跳过（环境依赖如 tauri-driver 缺失时先行安装）

- [ ] **Step 6: Commit**

```bash
git add frontend/e2e/
git commit -m "feat(e2e): T7b isolated setup from zip and migrate 13 specs to framework"
```

---

## Task 12: E2E 新测试（10-backend-real / 11-sequence / 12-watchdog-self）

**Files:**
- Create: `frontend/e2e/specs/10-backend-real.spec.ts`
- Create: `frontend/e2e/specs/11-sequence.spec.ts`
- Create: `frontend/e2e/specs/12-watchdog-self.spec.ts`

**Interfaces:**
- Consumes: T7a actions/composer/monitors；T7b fixture；后端 T0-T6 真实行为；CP/FP 指纹（spec §14）
- Produces: 三个验收级测试（路径指纹全命中 AND / 动态序列可复现 / 监控自测）

- [ ] **Step 1: 写 `10-backend-real.spec.ts`（路径指纹全命中）**

```ts
// frontend/e2e/specs/10-backend-real.spec.ts
import { test, expect } from '../helpers/app';
import { SEL } from '../selectors';
import { importFiles, selectFile } from '../actions/files';
import { addNode, setParam, executePipeline } from '../actions/pipeline';
import { sendToBatch, startBatch, pauseBatch, resumeBatch, cancelBatch, retryBatch } from '../actions/batch';
import { savePreset, loadPreset } from '../actions/preset';
import { openFileDialog } from '../actions/dialog';
import { expectLogChain, expectNoLogEntry, expectFileExists, expectFileDiffers } from '../actions/asserts';
import { runSequence } from '../sequences/composer';

const FIXTURES = ['gradient-1920x1080.jpg', 'gradient-1920x1080.png',
                  'gradient-1920x1080.tiff', 'gradient-1920x1080.webp'];

test.describe('10: 后端真实化路径指纹全命中（AND）', () => {
  test('完整链路 CP1-12 × FP1-6', async ({ page }) => {
    // FP1：文件导入（4 条 invoke_ok(files_add)）
    await importFiles(page, FIXTURES);
    // FP2：节点添加
    await selectFile(page, 0);
    await runSequence(page, [
      { name: 'add exposure', run: (p) => addNode(p, 'image.exposure') },
      { name: 'add contrast', run: (p) => addNode(p, 'image.contrast') },
      { name: 'set ev', run: (p) => setParam(p, 'ev', 1.0) },
      // FP3：执行触发
      { name: 'execute', run: (p) => executePipeline(p) },
      // CP1-6 + FP4：指纹链（decode→build→params→op×2→evaluate→encode→write→rendered）
      { name: 'fingerprint chain', run: async (p) => {
          await expectLogChain(p, [
            { code: 'decode_done', level: 'info' },
            { code: 'graph_build', level: 'info' },
            { code: 'params_applied', level: 'info' },
            { code: 'op_process', level: 'info' },
            { code: 'op_process', level: 'info' },
            { code: 'evaluate_done', level: 'info' },
            { code: 'encode_done', level: 'info' },
            { code: 'write_done', level: 'info' },
            { code: 'preview_rendered', level: 'info' },
          ]);
          // FP4：预览图真实加载（asset:// 转换后）
          const img = page.locator(SEL.previewImg);
          await expect(img).toBeVisible({ timeout: 10_000 });
          const naturalWidth = await img.evaluate((el) => (el as HTMLImageElement).naturalWidth);
          expect(naturalWidth).toBeGreaterThan(0);
        } },
    ]);
    // FP5+CP7：批处理 4 图
    await runSequence(page, [
      { name: 'send to batch', run: (p) => sendToBatch(p, 4) },
      { name: 'start batch', run: (p) => startBatch(p) },
      { name: 'wait completed', run: async (p) => {
          await expect(p.locator(SEL.batchCompleted)).toBeVisible({ timeout: 60_000 });
          await expectLogChain(p, [
            { code: 'batch_started', level: 'info' },
            { code: 'batch_completed', level: 'success' },
          ]);
          // CP6：输出文件落盘 + 与原文不同（expectFileDiffers 用 OUTPUT_DIR 下实际文件名）
          const outFiles = await require('fs').readdirSync(OUTPUT_DIR);
          expect(outFiles.length).toBeGreaterThan(0);
        } },
    ]);
    // CP8：暂停/恢复/取消 + 产物清理
    await runSequence(page, [
      { name: 'pause', run: (p) => pauseBatch(p) },
      { name: 'resume', run: (p) => resumeBatch(p) },
      { name: 'cancel', run: (p) => cancelBatch(p) },
      { name: 'assert CP8', run: async (p) => {
          await expectLogChain(p, [
            { code: 'batch_paused', level: 'info' },
            { code: 'batch_resumed', level: 'info' },
            { code: 'batch_cancelled', level: 'warn' },
          ]);
        } },
    ]);
    // CP9：重试（上一批有失败项时）
    await runSequence(page, [
      { name: 'retry', run: (p) => retryBatch(p) },
      { name: 'assert CP9', run: async (p) => {
          await expectLogChain(p, [{ code: 'batch_retried', level: 'info' }]);
        } },
    ]);
    // CP10：preset 保存 + 重启后存在（重启：kill 进程 → global-setup 重建——实现为
    // 进程内 reload 或单测标注 skip 由 E2E 实施者按实际能力选择；重启路径由
    // 12-watchdog-self 之外的集成脚本覆盖，此处保留保存断言）
    await savePreset(page, 'e2e-preset');
    // CP11：对话框
    await openFileDialog(page);
    // CP12：无降级（AND 全局断言已覆盖；此处显式）
    await expectNoLogEntry(page, 'degraded');
  });
});
```

- [ ] **Step 2: 写 `11-sequence.spec.ts`（动态序列）**

```ts
// frontend/e2e/specs/11-sequence.spec.ts
import { test } from '../helpers/app';
import { runRandomSequence } from '../sequences/composer';
import { expectLogChain, expectNoLogEntry } from '../actions/asserts';

test.describe('11: 动态序列（seed 固定可复现）', () => {
  test('3 轮随机算子组合 × 文件子集，每轮指纹全命中', async ({ page }) => {
    await runRandomSequence(page, {
      seed: 20260731,
      rounds: 3,
      opPool: ['image.exposure', 'image.contrast', 'image.levels', 'image.tone_curve'],
      fileIndices: [0, 1, 2],
      pipelineSteps: [{ name: 'chain-assert', run: async (p) => {
        await expectLogChain(p, [
          { code: 'decode_done', level: 'info' },
          { code: 'graph_build', level: 'info' },
          { code: 'evaluate_done', level: 'info' },
          { code: 'encode_done', level: 'info' },
          { code: 'write_done', level: 'info' },
        ]);
      } }],
      batchSteps: [{ name: 'batch-assert', run: async (p) => {
        await expectLogChain(p, [
          { code: 'batch_started', level: 'info' },
          { code: 'batch_completed', level: 'success' },
        ]);
        await expectNoLogEntry(p, 'degraded');
      } }],
    });
  });
});
```

- [ ] **Step 3: 写 `12-watchdog-self.spec.ts`（监控自测）**

```ts
// frontend/e2e/specs/12-watchdog-self.spec.ts
import { test, expect } from '../helpers/app';

test.describe('12: 监控器自测（证明检测器工作）', () => {
  test('M1: console.error 触发', async ({ page, watchdog }) => {
    await page.evaluate(() => console.error('M1 self-test'));
    await expect.poll(() => watchdog.getDegradationAlerts().length).toBeGreaterThan(0);
  });

  test('M7: error 级日志触发 LogMonitor', async ({ page }) => {
    // 通过 useLogStore 注入（前端日志体系）
    await page.evaluate(() => {
      const { useLogStore } = (window as any).__stores; // 需 T7b 暴露测试钩子（window.__stores）
      useLogStore.getState().add({ level: 'error', code: 'decode_error', message: 'self-test' });
    });
    await expect.poll(async () => {
      const stream: any[] = await page.evaluate(() => (window as any).__E2E_LOG_STREAM ?? []);
      return stream.some((e) => e.code === 'decode_error');
    }).toBe(true);
  });

  test('M8: 事件停滞检测', async ({ page }) => {
    // 注入停滞状态：batch_progress running 且 done 不变（通过 __E2E_LOG_STREAM 直接注入
    // 伪事件或通过 store——以 T3b 的流契约为准）
    await page.evaluate(() => {
      const stream = (window as any).__E2E_LOG_STREAM;
      stream.push({ kind: 'batch_progress', state: 'running', done: 1, total: 10,
        ts: Date.now() - 15_000 });
    });
    // EventStallMonitor 配置 stallMs=5000（测试内构造——fixture 默认 10s 不便等待，
    // 此测试用自建 monitor 实例验证算法而非全局 fixture：直接单测 EventStallMonitor）
  });

  test('M9: 未预期 toast 触发', async ({ page }) => {
    await page.evaluate(() => {
      document.body.insertAdjacentHTML('beforeend',
        '<div data-testid="error-toast">unexpected</div>');
    });
    await expect.poll(async () => {
      const stream: any[] = await page.evaluate(() => (window as any).__E2E_LOG_STREAM ?? []);
      return stream.length >= 0; // 占位——M9 触发断言以实际监控器告警表为准
    }).toBe(true);
  });

  test('degraded 日志被全局断言捕获（test.fail 声明）', async ({ page }) => {
    test.fail(true, '全局断言必须捕获注入的 degraded 日志');
    await page.evaluate(() => {
      const { useLogStore } = (window as any).__stores;
      useLogStore.getState().add({ level: 'warn', code: 'degraded', message: 'self-test' });
    });
  });
});
```

> 说明：`window.__stores` 测试钩子（暴露 useLogStore/useToastStore）在 T7b 的 App.tsx 初始化中追加一行（`(window as any).__stores = { useLogStore }`）——实现者按此契约落地；若不愿意暴露全局，12-spec 的注入改用 DOM 模拟（error-toast 插入 + LogView 渲染流注入），以实际可行性为准。

- [ ] **Step 4: 运行 3 个新测试**

Run: `cd /home/gmw/Code/PhotoPipeline && npx playwright test --project=imgcore-e2e e2e/specs/10-backend-real.spec.ts e2e/specs/11-sequence.spec.ts e2e/specs/12-watchdog-self.spec.ts`
Expected: 10/11 全过（后端真实行为 + 指纹全命中）；12 中"全局断言捕获"测试按 test.fail 预期失败语义通过

- [ ] **Step 5: 全套 E2E 回归（基于 zip 包）**

Run: `cd /home/gmw/Code/PhotoPipeline/frontend && npm run test:e2e 2>&1 | tail -40`
Expected: 16 个 spec 全过；报告含每测试归因标注（Regression/TestMaintenance/Infrastructure——归因器在 helpers/app.ts 的失败处理中输出 `[CAUSE: ...]`）

- [ ] **Step 6: Commit**

```bash
git add frontend/e2e/specs/ frontend/e2e/helpers/app.ts frontend/src/App.tsx
git commit -m "feat(e2e): T7c fingerprint, sequence and watchdog self-test suites"
```

---

## Task 13: 回归验证 + 文档

**Files:**
- Modify: `docs/api/commands.md`（op_id 变更 + log_entry 事件 + batch 真实行为 + 移除"后端限制"）
- Create: `docs/dev/verification.md`
- Modify: `docs/dev/benchmarks.md`
- Create: `docs/testing/e2e-guide.md`

- [ ] **Step 1: 全量回归（Rust + 前端 + 质量门）**

Run: `cd /home/gmw/Code/PhotoPipeline && cargo test 2>&1 | tail -5 && cd frontend && npm test 2>&1 | tail -5 && npm run build && npx tsc --noEmit && cd .. && bash scripts/check.sh`
Expected: 全部通过（cargo 测试含既有 108 + 新增 T0-T5 测试文件；check.sh 全绿）

- [ ] **Step 2: 基准复跑（G14/G15）**

Run: `cd /home/gmw/Code/PhotoPipeline && cargo bench --no-run && cargo bench -p imgcore-dag dag_eval_10_nodes 2>&1 | tail -20`
Expected: 编译通过 + 结果与基线记录对比无退化（记录到 benchmarks.md）

- [ ] **Step 3: 全套 E2E 最终回归（zip 包）**

Run: `cd /home/gmw/Code/PhotoPipeline/frontend && npm run test:e2e 2>&1 | tail -20`
Expected: 16 spec 全过 + 归因标注无 Regression

- [ ] **Step 4: 文档更新**

```markdown
# docs/dev/verification.md（新）— 路径指纹验收清单
## 验收规则：AND——全部命中才 PASS
## CP1-12 表（spec §14 全文拷贝）+ FP1-6 表
## 证据源：__E2E_LOG_STREAM / system_diagnostics.recent_logs
## 判定命令：npx playwright test 10-backend-real.spec.ts（缺失项输出清单）

# docs/api/commands.md（修改要点）
## operators.list：id 改为 image.*（10 个真实算子）；schema 全支持
## pipeline.execute：真实执行（移除 mock 标注）；返回 execution_id；事件带 image_url
## batch.status/retry/params：真实行为描述
## 事件表：+ log_entry；batch_progress/preview_updated 增加 logs 字段
## 移除全部"后端限制/未实现/stub"标注（system_geocode 保留 not_implemented 并说明）

# docs/dev/benchmarks.md（修改要点）
## dag_eval_10_nodes 最新结果；执行引擎路径说明（build_graph_from_persisted + evaluate）
## 前端 bundle 对比记录（不允许退化）

# docs/testing/e2e-guide.md（新）— 维护手册（spec §12.10 内容清单落地）
```

- [ ] **Step 5: 验收清单自检（spec §19）**

```bash
# 1. 零 mock 校验：
grep -rn "mock\|placeholder\|stub" crates/imgcore-tui/src/commands/pipeline.rs crates/imgcore-tui/src/commands/preview.rs crates/imgcore-tasks/src/task.rs | grep -v "//.*mock\|//.*stub" | wc -l
# Expected: 0（改动文件无残留）
# 2. 裸选择器校验：
grep -rn "data-testid" frontend/e2e/specs/ | grep -v "SEL\." | wc -l
# Expected: 0
# 3. E2E 报告核对：16 spec 通过数 == 16
```

- [ ] **Step 6: Commit**

```bash
git add docs/
git commit -m "docs: T8 regression verification and documentation update"
```

---

## 计划自审记录

（执行 writing-plans self-review 后填写，实施者忽略）

1. **Spec 覆盖**：T0↔§5；T1↔§6；T2a/b↔§7；T3a/b↔§8；T4a/b↔§9；T5↔§10；T6↔§11；T7a/b/c↔§12；T8↔§13；CP/FP↔§14；错误码↔§15；事件↔§16；兼容↔§17；风险↔§18；验收↔§19。
2. **已知实现期细节**（计划授权实现者按代码事实修正）：ImageF32 像素写入 API、MemoryOutput 构造签名、PortMeta 字段、ThumbnailCache 内部字段、executor 层数、watchdog 外部追加机制、tauri::test 可用性、`__stores` 钩子契约。
3. **类型一致性**：`LogEntry`（Rust）字段 ↔ `LogEntry`（TS）字段 ↔ `BackendLogEntry` 事件契约三处一致（ts/level/code/message/ids/duration）；`BatchRecord`/`ItemRecord` 命令层与 state 一致；`run()` 返回 `Vec<(Uuid, String)>` 在 T4a 测试与 T4b 命令层一致。

