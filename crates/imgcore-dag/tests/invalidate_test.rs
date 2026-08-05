//! audit F20 回归测试：`Scheduler::set_param` 必须沿依赖边失效下游缓存
//! （否则 evaluate 时清洁节点跳过，下游输出陈旧）；`last_good_params` 在
//! evaluate 成功后写入。

use std::any::Any;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, RwLock};

use imgcore_buffer::{ColorSpaceTag, ImageF32, SharedImage};
use imgcore_dag::{Graph, Scheduler};
use imgcore_ops_sdk::{ImageOp, OpContext, OpError};
use serde_json::Value;

fn static_schema() -> &'static Value {
    Box::leak(Box::new(
        serde_json::json!({"type":"object","properties":{}}),
    ))
}

/// 计数算子：每次 `process` 递增调用计数并原样返回输入。
#[derive(Clone)]
struct CountingOp {
    id: String,
    calls: Arc<AtomicUsize>,
}

impl ImageOp for CountingOp {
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
    fn process(
        &self,
        _: &mut OpContext,
        inputs: &[SharedImage],
    ) -> Result<Vec<SharedImage>, OpError> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        let img = inputs
            .first()
            .cloned()
            .unwrap_or_else(|| Arc::new(ImageF32::new(1, 1, 4, ColorSpaceTag::LinearRgb).unwrap()));
        Ok(vec![img])
    }
    fn clone_box(&self) -> Box<dyn ImageOp> {
        Box::new(self.clone())
    }
}

/// A → B 图：`set_param(A)` 后 B 必须重算（audit F20 HIGH——此前只置 A dirty，
/// B 作为清洁节点被跳过，输出陈旧）。
#[test]
fn set_param_invalidates_downstream() {
    let b = CountingOp {
        id: "b".into(),
        calls: Arc::new(AtomicUsize::new(0)),
    };
    let b_calls = Arc::clone(&b.calls);

    let mut g = Graph::new();
    let a = g.add_node(Box::new(imgcore_ops_sdk::MemoryInput::new(
        "a",
        Arc::new(ImageF32::new(2, 2, 4, ColorSpaceTag::Srgb).unwrap()),
    )));
    let b_id = g.add_node(Box::new(b));
    g.connect(a, 0, b_id, 0).unwrap();

    let g = Arc::new(RwLock::new(g));
    let sched = Scheduler::new(Arc::clone(&g));

    // 首次求值：A、B 各跑一次
    sched.evaluate().unwrap();
    assert_eq!(b_calls.load(Ordering::SeqCst), 1, "initial eval runs B once");

    // 无参数变更再求值：清洁节点跳过，B 不重算
    sched.evaluate().unwrap();
    assert_eq!(b_calls.load(Ordering::SeqCst), 1, "clean B must be skipped");

    // set_param(A) → 下游 B 必须失效并重算
    sched.set_param(a, serde_json::json!({})).unwrap();
    sched.evaluate().unwrap();
    assert_eq!(
        b_calls.load(Ordering::SeqCst),
        2,
        "B must be re-evaluated after A's param change (stale cache regression)"
    );

    // 反向：set_param(B) 只失效 B，不重算 A（无影响，但 B 重算）
    sched.set_param(b_id, serde_json::json!({})).unwrap();
    sched.evaluate().unwrap();
    assert_eq!(
        b_calls.load(Ordering::SeqCst),
        3,
        "B re-evaluated after its own param change"
    );
}

/// `last_good_params` 在 evaluate 成功后写入（audit F20——此前从未写入）。
#[test]
fn last_good_params_written_after_evaluate() {
    let mut g = Graph::new();
    let b = CountingOp {
        id: "b".into(),
        calls: Arc::new(AtomicUsize::new(0)),
    };
    let a = g.add_node(Box::new(imgcore_ops_sdk::MemoryInput::new(
        "a",
        Arc::new(ImageF32::new(2, 2, 4, ColorSpaceTag::Srgb).unwrap()),
    )));
    let b_id = g.add_node(Box::new(b));
    g.connect(a, 0, b_id, 0).unwrap();

    let g = Arc::new(RwLock::new(g));
    let sched = Scheduler::new(Arc::clone(&g));

    // 求值前：无 last_good_params
    {
        let g = g.read().unwrap();
        assert!(
            g.get_node(b_id).unwrap().last_good_params.is_none(),
            "no last_good_params before first evaluation"
        );
    }

    sched.evaluate().unwrap();
    {
        let g = g.read().unwrap();
        let desc = g.get_node(b_id).unwrap();
        assert!(
            desc.last_good_params.is_some(),
            "last_good_params must be written after successful evaluation"
        );
    }
}
