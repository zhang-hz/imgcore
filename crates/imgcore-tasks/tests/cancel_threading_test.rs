//! audit P0-E-7 回归测试：取消令牌贯穿执行链（层边界 + 算子内）。
//!
//! 修复前 `execute_layer_parallel` 在算子内用 `OpContext::new()` 自建独立
//! CancelToken，算子内 `ctx.cancel.is_cancelled()` 永远观察不到外部取消。
//! 修复后调用方令牌被注入 OpContext —— 本测试用"阻塞算子"确定性验证：
//! 算子 process 期间外部置位取消 → 算子内检查必须命中。

use imgcore_buffer::{ColorSpaceTag, ImageF32, SharedImage};
use imgcore_dag::Graph;
use imgcore_ops_builtin::ops::input::ImageInput;
use imgcore_ops_sdk::{ImageOp, OpContext, OpError};
use serde_json::Value;
use std::any::Any;
use std::sync::{Arc, Mutex};

/// 阻塞型测试算子：进入 process 后发信号、阻塞等放行，随后检查 ctx.cancel。
#[derive(Clone)]
struct CancelObserveOp {
    id: String,
    /// 进入 process 的信号（测试线程据此协调时序）。
    entered: std::sync::mpsc::Sender<()>,
    /// 放行通道（测试线程发送后本算子继续执行）。
    release: Arc<Mutex<std::sync::mpsc::Receiver<()>>>,
}

impl ImageOp for CancelObserveOp {
    fn id(&self) -> &str {
        &self.id
    }
    fn schema(&self) -> &Value {
        static S: std::sync::OnceLock<Value> = std::sync::OnceLock::new();
        S.get_or_init(|| serde_json::json!({}))
    }
    fn params(&self) -> &Value {
        static P: std::sync::OnceLock<Value> = std::sync::OnceLock::new();
        P.get_or_init(|| serde_json::json!({}))
    }
    fn set_params(&mut self, _params: Value) -> Result<(), imgcore_ops_sdk::SchemaError> {
        Ok(())
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
    fn clone_box(&self) -> Box<dyn ImageOp> {
        Box::new(self.clone())
    }

    fn process(
        &self,
        ctx: &mut OpContext,
        inputs: &[SharedImage],
    ) -> Result<Vec<SharedImage>, OpError> {
        let _ = self.entered.send(());
        // 阻塞等待测试线程放行（模拟长任务；期间取消令牌可能在另一线程置位）
        let release = self
            .release
            .lock()
            .map_err(|_| OpError::internal_msg("release lock poisoned"))?;
        let _ = release
            .recv()
            .map_err(|_| OpError::internal_msg("release channel closed"))?;
        drop(release);
        // 算子内检查 ctx.cancel（修复点：ctx.cancel 必须反映调用方令牌）
        if ctx.cancel.is_cancelled() {
            return Err(OpError::InvalidInput("cancelled inside op".into()));
        }
        Ok(inputs.to_vec())
    }
}

/// 确定性验证：算子 process 执行期间外部置位取消 → 算子内 ctx.cancel 命中。
#[test]
fn cancel_token_reaches_op_context_inside_operator() {
    use imgcore_tasks::CancelToken;

    let (entered_tx, entered_rx) = std::sync::mpsc::channel();
    let (release_tx, release_rx) = std::sync::mpsc::channel();

    let mut g = Graph::new();
    let img = Arc::new(ImageF32::new(8, 8, 4, ColorSpaceTag::LinearRgb).unwrap());
    let input_id = g.add_node(Box::new(ImageInput::from_memory("input", img)));
    let observe_id = g.add_node(Box::new(CancelObserveOp {
        id: "observe".into(),
        entered: entered_tx,
        release: Arc::new(Mutex::new(release_rx)),
    }));
    g.connect(input_id, 0, observe_id, 0).unwrap();

    let token = CancelToken::new();
    let token_for_thread = token.clone();
    let handle = std::thread::spawn(move || {
        imgcore_tasks::execute_layer_parallel(&mut g, &token_for_thread)
    });

    // 等算子进入 process（阻塞），随后在另一线程置位取消信号
    entered_rx
        .recv_timeout(std::time::Duration::from_secs(10))
        .expect("op should enter process");
    token.cancel();
    release_tx.send(()).expect("release send");

    let result = handle.join().expect("execution thread panicked");
    assert!(
        result.is_err(),
        "算子内必须观察到注入的取消令牌（ctx.cancel 反映调用方令牌），got {result:?}"
    );
    // 且报错必须是取消语义（InvalidInput "cancelled"），而非其他错误
    match result {
        Err(imgcore_ops_sdk::OpError::InvalidInput(msg)) => {
            assert!(msg.contains("cancelled"), "unexpected error: {msg}");
        }
        other => panic!("expected InvalidInput(cancelled), got {other:?}"),
    }
}

/// 预置位取消：层边界检查直接中止，算子 process 不被调用。
#[test]
fn pre_cancelled_token_aborts_before_operator() {
    use imgcore_tasks::CancelToken;

    let (entered_tx, entered_rx) = std::sync::mpsc::channel();
    let (_release_tx, release_rx) = std::sync::mpsc::channel();

    let mut g = Graph::new();
    let img = Arc::new(ImageF32::new(4, 4, 3, ColorSpaceTag::LinearRgb).unwrap());
    let input_id = g.add_node(Box::new(ImageInput::from_memory("input", img)));
    let observe_id = g.add_node(Box::new(CancelObserveOp {
        id: "observe".into(),
        entered: entered_tx,
        release: Arc::new(Mutex::new(release_rx)),
    }));
    g.connect(input_id, 0, observe_id, 0).unwrap();

    let token = CancelToken::new();
    token.cancel();
    let result = imgcore_tasks::execute_layer_parallel(&mut g, &token);
    assert!(result.is_err(), "pre-cancelled execution must error");

    // 层边界检查中止 → 算子 process 从未被调用（通道无信号）
    assert!(
        entered_rx.try_recv().is_err(),
        "operator must not run when cancelled at layer boundary"
    );
}
