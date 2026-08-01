//! T2a 验收：图恢复 + 真实执行（数学精确断言，32 位浮点域）
use imgcore_buffer::{ColorSpaceTag, ImageF32};
use imgcore_dag::persistence::{PersistedEdge, PersistedGraph, PersistedNode};
use imgcore_ops_builtin::registry::register_all;
use imgcore_ops_sdk::OpRegistry;
use imgcore_tasks::execution::{
    build_graph_from_persisted, execute_built_graph, resolve_op_id, GraphBuildError,
};
use std::sync::Arc;
use uuid::Uuid;

/// 填充 3 通道（无 alpha）灰度图。
///
/// 注：brief 原稿用 4 通道，但 image.exposure 保留 alpha 通道不变（见
/// imgcore-ops-builtin/src/ops/exposure.rs 文档），4 通道下 alpha 停在 0.5，
/// 无法满足 "所有像素 ≈ 1.0" 的数学断言；3 通道下所有像素都参与 RGB 缩放。
fn gray_image(v: f32, w: u32, h: u32) -> Arc<ImageF32> {
    let mut img = ImageF32::new(w, h, 3, ColorSpaceTag::Srgb).unwrap();
    img.as_slice_mut().fill(v);
    Arc::new(img)
}

/// 单链图：image.input → image.exposure（前端图的节点顺序即执行顺序）。
fn exposure_graph(ev: f64, _input: Arc<ImageF32>) -> PersistedGraph {
    let mut g = PersistedGraph::default();
    let in_node = PersistedNode {
        id: Uuid::new_v4(),
        op_id: "image.input".into(),
        params: serde_json::json!({}),
        label: None,
        enabled: true,
        position: None,
    };
    let exp_node = PersistedNode {
        id: Uuid::new_v4(),
        op_id: "image.exposure".into(),
        params: serde_json::json!({ "ev": ev }),
        label: None,
        enabled: true,
        position: None,
    };
    g.nodes.push(in_node.clone());
    g.nodes.push(exp_node.clone());
    g.edges.push(PersistedEdge {
        id: Uuid::new_v4(),
        src: in_node.id,
        src_port: "out".into(),
        dst: exp_node.id,
        dst_port: "in".into(),
    });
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
    let pixels = out.as_slice();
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
    for p in out.as_slice() {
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
    persisted.nodes.push(PersistedNode {
        id: Uuid::new_v4(),
        op_id: "image.exposure".into(),
        params: serde_json::json!({ "ev": 1.0 }),
        label: None,
        enabled: true,
        position: None,
    });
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
    persisted.nodes.push(PersistedNode {
        id: Uuid::new_v4(),
        op_id: "builtin:lut3d".into(),
        params: serde_json::json!({}),
        label: None,
        enabled: true,
        position: None,
    });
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
    persisted.nodes.push(PersistedNode {
        id: a,
        op_id: "image.exposure".into(),
        params: serde_json::json!({}),
        label: None,
        enabled: true,
        position: None,
    });
    persisted.edges.push(PersistedEdge {
        id: Uuid::new_v4(),
        src: a,
        src_port: "out".into(),
        dst: Uuid::new_v4(),
        dst_port: "in".into(),
    });
    let err = build_graph_from_persisted(&persisted, input, &reg).unwrap_err();
    assert!(matches!(err, GraphBuildError::MissingEdgeNode { .. }));
}
