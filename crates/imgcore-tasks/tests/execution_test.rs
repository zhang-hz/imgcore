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
    let mut built = build_graph_from_persisted(&persisted, input, &reg, Arc::new(imgcore_io::CodecRegistry::new())).unwrap();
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
    let mut built = build_graph_from_persisted(&persisted, input, &reg, Arc::new(imgcore_io::CodecRegistry::new())).unwrap();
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
    let mut built = build_graph_from_persisted(&persisted, input, &reg, Arc::new(imgcore_io::CodecRegistry::new())).unwrap();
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
    let err = build_graph_from_persisted(&persisted, input, &reg, Arc::new(imgcore_io::CodecRegistry::new())).unwrap_err();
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
    let err = build_graph_from_persisted(&persisted, input, &reg, Arc::new(imgcore_io::CodecRegistry::new())).unwrap_err();
    assert!(matches!(err, GraphBuildError::MissingEdgeNode { .. }));
}

#[test]
fn cancelled_execution_returns_error_without_output() {
    // audit P0-E-3/7：取消令牌预置位 → 执行在层边界中止，
    // execute_built_graph 不得产出结果（上层据此不落缓存、不 emit 完成事件）。
    let mut reg = OpRegistry::new();
    register_all(&mut reg);
    let input = gray_image(0.5, 16, 16);
    let persisted = exposure_graph(1.0, input.clone());
    let mut built = build_graph_from_persisted(&persisted, input, &reg, Arc::new(imgcore_io::CodecRegistry::new())).unwrap();
    let cancel = imgcore_tasks::CancelToken::new();
    cancel.cancel();
    let err = execute_built_graph(&mut built, &cancel).unwrap_err();
    assert!(
        matches!(err, GraphBuildError::GraphExec(_)),
        "cancelled execution must return GraphExec, got {err:?}"
    );
}

/// 构造带全部内置 codec 的注册表（png 真实写盘/读回用，audit F20）。
fn codec_registry() -> Arc<imgcore_io::CodecRegistry> {
    let mut codec = imgcore_io::CodecRegistry::new();
    imgcore_io::registry::register_all_builtin(&mut codec);
    Arc::new(codec)
}

#[test]
fn output_node_writes_file() {
    // audit F20：含 image.output（destination 已配置）的管线执行成功，
    // 输出文件真实落盘；读回逐像素验证（PNG 8bit 量化，容差放宽）。
    let mut reg = OpRegistry::new();
    register_all(&mut reg);
    let codec = codec_registry();
    let input = gray_image(0.5, 16, 16);
    let dir = tempfile::tempdir().unwrap();
    let out_path = dir.path().join("out.png");

    let mut persisted = PersistedGraph::default();
    let in_node = PersistedNode {
        id: Uuid::new_v4(),
        op_id: "image.input".into(),
        params: serde_json::json!({}),
        label: None,
        enabled: true,
        position: None,
    };
    let out_node = PersistedNode {
        id: Uuid::new_v4(),
        op_id: "image.output".into(),
        params: serde_json::json!({ "destination": out_path.to_str().unwrap() }),
        label: None,
        enabled: true,
        position: None,
    };
    persisted.nodes.push(in_node.clone());
    persisted.nodes.push(out_node.clone());
    persisted.edges.push(PersistedEdge {
        id: Uuid::new_v4(),
        src: in_node.id,
        src_port: "out".into(),
        dst: out_node.id,
        dst_port: "in".into(),
    });

    let mut built =
        build_graph_from_persisted(&persisted, input, &reg, Arc::clone(&codec)).unwrap();
    let cancel = imgcore_tasks::CancelToken::new();
    let out = execute_built_graph(&mut built, &cancel).unwrap();
    assert!(out_path.exists(), "输出文件必须真实落盘");
    assert_eq!((out.width(), out.height()), (16, 16));

    // 读回验证：全灰 0.5 → PNG → 读回 ≈ 0.5（8bit 量化误差 ≤ 1/255）。
    // 输入为 3 通道图，writer 补 alpha=255——只断言 RGB 通道，跳过 alpha。
    let rt = tokio::runtime::Builder::new_current_thread()
        .build()
        .unwrap();
    let (back, _meta) = rt.block_on(codec.read(&out_path)).unwrap();
    for (i, p) in back.as_slice().iter().enumerate() {
        if i % 4 == 3 {
            continue; // alpha 通道（writer 补 255）
        }
        assert!((p - 0.5).abs() < 0.01, "写盘读回像素应 ≈ 0.5，实际 {p}");
    }
}

#[test]
fn output_node_without_destination_errors_at_build() {
    // audit F20：destination 未配置 → build 期明确报错（ParamError 可读错误），
    // 而非执行期 NotImplemented 传播。
    let mut reg = OpRegistry::new();
    register_all(&mut reg);
    let input = gray_image(0.5, 8, 8);
    let mut persisted = PersistedGraph::default();
    persisted.nodes.push(PersistedNode {
        id: Uuid::new_v4(),
        op_id: "image.output".into(),
        params: serde_json::json!({ "destination": "" }),
        label: None,
        enabled: true,
        position: None,
    });
    let err = build_graph_from_persisted(
        &persisted,
        input,
        &reg,
        Arc::new(imgcore_io::CodecRegistry::new()),
    )
    .unwrap_err();
    match err {
        GraphBuildError::ParamError { message, .. } => {
            assert!(
                message.contains("destination"),
                "错误应说明 destination 缺失: {message}"
            );
        }
        other => panic!("期望 ParamError，实际 {other:?}"),
    }
}
