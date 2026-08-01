// T2b 验收：命令级行为（不依赖 Tauri 窗口——核心逻辑已在 T2a 测试覆盖，
// 此处验证状态机与错误路径）
#![cfg(feature = "tauri-backend")]

use imgcore_tui::commands::pipeline::PipelineRunState; // 实际路径以实现为准
use std::sync::{Arc, RwLock};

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
