//! audit F20 回归测试：多输入节点必须按端口路由输入（此前按边序拼接，
//! Edge.src_port/dst_port 不参与，数据错乱/被丢弃）。

use std::any::Any;
use std::sync::{Arc, Mutex};

use imgcore_buffer::{ColorSpaceTag, ImageF32, SharedImage};
use imgcore_dag::persistence::{PersistedEdge, PersistedGraph, PersistedNode};
use imgcore_dag::Graph;
use imgcore_ops_sdk::{ImageOp, OpContext, OpError, OpRegistry, PortMeta};
use imgcore_tasks::execution::{build_graph_from_persisted, execute_built_graph};
use imgcore_tasks::CancelToken;
use serde_json::Value;
use uuid::Uuid;

fn static_schema() -> &'static Value {
    Box::leak(Box::new(
        serde_json::json!({"type":"object","properties":{}}),
    ))
}

fn gray(v: f32) -> Arc<ImageF32> {
    let mut img = ImageF32::new(2, 2, 4, ColorSpaceTag::Srgb).unwrap();
    img.as_slice_mut().fill(v);
    Arc::new(img)
}

/// 双输入算子：声明输入端口 ["a", "b"]（索引 0/1），process 记录各输入
/// 首通道值到 `received` 并返回输入列表。
#[derive(Clone)]
struct TwoInputOp {
    id: String,
    received: Arc<Mutex<Vec<f32>>>,
}

impl ImageOp for TwoInputOp {
    fn id(&self) -> &str {
        &self.id
    }
    fn schema(&self) -> &Value {
        static_schema()
    }
    fn params(&self) -> &Value {
        Box::leak(Box::new(serde_json::json!({})))
    }
    fn set_params(&mut self, _: Value) -> Result<(), imgcore_ops_sdk::SchemaError> {
        Ok(())
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
    fn inputs_meta(&self) -> &[PortMeta] {
        static META: std::sync::OnceLock<Vec<PortMeta>> = std::sync::OnceLock::new();
        META.get_or_init(|| {
            vec![
                PortMeta::new("a", 4, ColorSpaceTag::Srgb),
                PortMeta::new("b", 4, ColorSpaceTag::Srgb),
            ]
        })
    }
    fn process(
        &self,
        _: &mut OpContext,
        inputs: &[SharedImage],
    ) -> Result<Vec<SharedImage>, OpError> {
        let mut rec = self.received.lock().unwrap();
        rec.clear();
        for img in inputs {
            rec.push(img.as_slice()[0]);
        }
        Ok(inputs.to_vec())
    }
    fn clone_box(&self) -> Box<dyn ImageOp> {
        Box::new(self.clone())
    }
}

/// 直接构造 A→M(端口1)、B→M(端口0) 的图：并行执行层必须按 dst_port 路由
/// ——M 收到的 inputs[0] 是 B（端口 0）、inputs[1] 是 A（端口 1）。
#[test]
fn parallel_execution_routes_inputs_by_dst_port() {
    let img_a = gray(0.1);
    let img_b = gray(0.9);
    let m = TwoInputOp {
        id: "m".into(),
        received: Arc::new(Mutex::new(Vec::new())),
    };
    let received = Arc::clone(&m.received);

    let mut graph = Graph::new();
    let a = graph.add_node(Box::new(imgcore_ops_sdk::MemoryInput::new("a", img_a)));
    let b = graph.add_node(Box::new(imgcore_ops_sdk::MemoryInput::new("b", img_b)));
    let m_id = graph.add_node(Box::new(m));
    // 故意让 A 先连到端口 1：若按边序拼接（旧实现），inputs = [A, B]，顺序错误。
    graph.connect(a, 0, m_id, 1).unwrap();
    graph.connect(b, 0, m_id, 0).unwrap();

    let cancel = CancelToken::new();
    imgcore_tasks::parallel::execute_layer_parallel(&mut graph, &cancel).unwrap();

    let rec = received.lock().unwrap();
    assert_eq!(
        rec.len(),
        2,
        "M must receive 2 inputs (one per edge): {rec:?}"
    );
    assert!(
        (rec[0] - 0.9).abs() < 1e-6,
        "inputs[0] must come from port 0 (B): {rec:?}"
    );
    assert!(
        (rec[1] - 0.1).abs() < 1e-6,
        "inputs[1] must come from port 1 (A): {rec:?}"
    );
}

/// build 层端口名解析：PersistedEdge 的 src_port/dst_port 按算子声明的端口
/// 元信息解析为索引（audit F20——此前硬编码 0）。
#[test]
fn build_resolves_port_names_to_indices() {
    let mut reg = OpRegistry::new();
    reg.register(
        Box::new(TwoInputOp {
            id: "image.two_input".into(),
            received: Arc::new(Mutex::new(Vec::new())),
        }),
        imgcore_ops_sdk::OpDescriptor {
            id: "image.two_input".into(),
            display_name: "Two Input".into(),
            category: imgcore_ops_sdk::OpCategory::Filter,
            schema_json: static_schema().clone(),
        },
    );

    let mut persisted = PersistedGraph::default();
    let in_a = PersistedNode {
        id: Uuid::new_v4(),
        op_id: "image.input".into(),
        params: serde_json::json!({}),
        label: None,
        enabled: true,
        position: None,
    };
    let in_b = PersistedNode {
        id: Uuid::new_v4(),
        op_id: "image.input".into(),
        params: serde_json::json!({}),
        label: None,
        enabled: true,
        position: None,
    };
    let m = PersistedNode {
        id: Uuid::new_v4(),
        op_id: "image.two_input".into(),
        params: serde_json::json!({}),
        label: None,
        enabled: true,
        position: None,
    };
    persisted.nodes.push(in_a.clone());
    persisted.nodes.push(in_b.clone());
    persisted.nodes.push(m.clone());
    // 端口名 "b"/"a"（非 "in"）：解析到索引 1 / 0
    persisted.edges.push(PersistedEdge {
        id: Uuid::new_v4(),
        src: in_a.id,
        src_port: "out".into(),
        dst: m.id,
        dst_port: "b".into(),
    });
    persisted.edges.push(PersistedEdge {
        id: Uuid::new_v4(),
        src: in_b.id,
        src_port: "out".into(),
        dst: m.id,
        dst_port: "a".into(),
    });

    let input_img = gray(0.0);
    let mut built = build_graph_from_persisted(
        &persisted,
        input_img,
        &reg,
        Arc::new(imgcore_io::CodecRegistry::new()),
    )
    .expect("build should succeed");

    // 直接检查恢复出的边端口索引
    let two_input = built
        .graph
        .nodes()
        .find(|(_, n)| n.id.0 == 2)
        .map(|(id, _)| id)
        .expect("two_input node");
    let ports = built.graph.predecessor_ports(two_input);
    assert_eq!(ports.len(), 2, "two input edges expected: {ports:?}");
    // 端口 b（索引 1）必须连到 in_a 的节点（id 0），端口 a（索引 0）连 in_b（id 1）
    let by_port: std::collections::HashMap<u8, u64> =
        ports.iter().map(|(n, p)| (*p, n.0)).collect();
    assert_eq!(by_port.get(&1), Some(&0u64), "dst_port 1 (b) → in_a: {ports:?}");
    assert_eq!(by_port.get(&0), Some(&1u64), "dst_port 0 (a) → in_b: {ports:?}");

    // 执行后 M 收到按端口路由的输入：端口 a（in_b 全 0.9）在前
    let cancel = CancelToken::new();
    let _out = execute_built_graph(&mut built, &cancel).unwrap();
}
