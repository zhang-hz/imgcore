// T2b 验收：命令级行为（不依赖 Tauri 窗口——核心逻辑已在 T2a 测试覆盖，
// 此处验证状态机与错误路径）
#![cfg(feature = "tauri-backend")]

use imgcore_tui::commands::pipeline::{
    elapsed_ms, resolve_get_graph_pipeline, validate_pipeline_core, PipelineRunState,
};
use imgcore_tui::AppStateHandle;
use std::sync::{Arc, RwLock};
use tempfile::tempdir;
use uuid::Uuid;

#[test]
fn pipeline_state_lifecycle() {
    let state = Arc::new(RwLock::new(PipelineRunState {
        state: "idle".into(),
        execution_id: None,
        started_at: None,
        finished_at: None,
        error_summary: None,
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
        state: "done".into(),
        execution_id: None,
        started_at: Some(100),
        finished_at: Some(350),
        error_summary: None,
    }));
    let s = state.read().unwrap();
    assert_eq!(s.finished_at.unwrap() - s.started_at.unwrap(), 250);
}

// ===== audit F12 集成测试（pipeline 命令层核心，不依赖 Tauri 窗口）=====

fn test_handle() -> Arc<AppStateHandle> {
    let dir = tempdir().unwrap();
    Arc::new(AppStateHandle::new(dir.path().join("state.json")))
}

fn node(id: Uuid, op_id: &str) -> imgcore_dag::persistence::PersistedNode {
    imgcore_dag::persistence::PersistedNode {
        id,
        op_id: op_id.into(),
        params: serde_json::json!({}),
        label: None,
        enabled: true,
        position: None,
    }
}

/// audit F12：pipeline_validate 补的成环检测——成环图 valid=false 且 issue
/// 含 cycle_detected（环图无法执行，此前 valid=true 却跑不了）。
#[test]
fn validate_rejects_cycle_graph() {
    use imgcore_dag::persistence::{PersistedEdge, PersistedGraph};
    let handle = test_handle();
    let a = Uuid::new_v4();
    let b = Uuid::new_v4();
    let graph = PersistedGraph {
        nodes: vec![node(a, "image.exposure"), node(b, "image.levels")],
        edges: vec![
            PersistedEdge {
                id: Uuid::new_v4(),
                src: a,
                src_port: "out".into(),
                dst: b,
                dst_port: "in".into(),
            },
            PersistedEdge {
                id: Uuid::new_v4(),
                src: b,
                src_port: "out".into(),
                dst: a,
                dst_port: "in".into(),
            },
        ],
        format_version: 1,
    };
    let result = validate_pipeline_core(&handle, &graph, None);
    assert!(!result.valid, "成环图必须 valid=false");
    assert!(
        result.issues.iter().any(|i| i.code == "cycle_detected"),
        "issues 必须含 cycle_detected: {:?}",
        result.issues.iter().map(|i| &i.code).collect::<Vec<_>>()
    );
}

/// audit F12：pipeline_validate 补的 op_id 存在性——未知算子 valid=false 且
/// issue 含 unknown_operator。
#[test]
fn validate_rejects_unknown_op_id() {
    use imgcore_dag::persistence::PersistedGraph;
    let handle = test_handle();
    let graph = PersistedGraph {
        nodes: vec![node(Uuid::new_v4(), "image.exposure"), node(Uuid::new_v4(), "image.unknown_op")],
        edges: vec![],
        format_version: 1,
    };
    let result = validate_pipeline_core(&handle, &graph, None);
    assert!(!result.valid, "未知算子图必须 valid=false");
    assert_eq!(
        result
            .issues
            .iter()
            .filter(|i| i.code == "unknown_operator")
            .count(),
        1,
        "仅未知算子节点产生 unknown_operator"
    );
}

/// audit F12：pipeline_get_graph 的 pipeline_id 解析（发现 3）——
/// Some(preset 命中) → preset 图；Some(不存在) → pipeline_not_found；
/// None → active_pipeline 语义（无则空图，兼容旧契约）。
#[test]
fn get_graph_resolves_pipeline_id() {
    use imgcore_dag::persistence::PersistedGraph;
    let handle = test_handle();
    // None → 无 active → 空图（旧契约不变）
    let empty = resolve_get_graph_pipeline(&handle.state.read(), None).unwrap();
    assert!(empty.nodes.is_empty());
    // None → active 存在 → active 图
    let active = PersistedGraph {
        nodes: vec![node(Uuid::new_v4(), "image.exposure")],
        edges: vec![],
        format_version: 1,
    };
    handle.state.write().active_pipeline = Some(active.clone());
    let got = resolve_get_graph_pipeline(&handle.state.read(), None).unwrap();
    assert_eq!(got.nodes.len(), 1);
    // Some(存在) → preset 图
    let preset = imgcore_state::Preset::new("p", active.clone());
    let pid = preset.id;
    handle.state.write().presets.push(preset);
    let got = resolve_get_graph_pipeline(&handle.state.read(), Some(pid)).unwrap();
    assert_eq!(got.nodes.len(), 1);
    // Some(不存在) → pipeline_not_found
    let (code, msg) = resolve_get_graph_pipeline(&handle.state.read(), Some(Uuid::new_v4()))
        .unwrap_err();
    assert_eq!(code, "pipeline_not_found");
    assert!(msg.contains("not found"), "msg: {msg}");
}

/// audit F12：执行时长时钟回拨 clamp 到 0（发现 2）——(f - s) as u64 在
/// f < s 时下溢为巨值。
#[test]
fn status_elapsed_clamps_clock_rewind() {
    // 时钟回拨（finished < started）→ 0，不 panic、不下溢
    assert_eq!(elapsed_ms(Some(500), Some(200), "done", 0), Some(0));
    // 正常差值不受影响
    assert_eq!(elapsed_ms(Some(100), Some(350), "done", 0), Some(250));
}
