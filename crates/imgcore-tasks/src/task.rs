use crate::execution::{build_graph_from_persisted, execute_built_graph};
use crate::BatchError;
use imgcore_buffer::ImageF32;
use imgcore_io::CodecRegistry;
use imgcore_meta::MetaDataBag;
use imgcore_ops_sdk::OpRegistry;
use imgcore_state::Preset;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};
use uuid::Uuid;

pub struct TaskResult {
    pub file_id: Uuid,
    pub output: Option<ImageF32>,
    pub output_path: Option<PathBuf>,
    pub meta: MetaDataBag,
    pub duration: Duration,
    pub error: Option<BatchError>,
}

impl TaskResult {
    pub fn success(
        file_id: Uuid,
        output: ImageF32,
        output_path: PathBuf,
        meta: MetaDataBag,
        duration: Duration,
    ) -> Self {
        Self {
            file_id,
            output: Some(output),
            output_path: Some(output_path),
            meta,
            duration,
            error: None,
        }
    }
    pub fn failure(file_id: Uuid, error: BatchError, duration: Duration) -> Self {
        Self {
            file_id,
            output: None,
            output_path: None,
            meta: MetaDataBag::new(),
            duration,
            error: Some(error),
        }
    }
}

pub struct BatchTask {
    pub file_id: Uuid,
    pub source_path: PathBuf,
    pub output_path: PathBuf,
    pub registry: Arc<CodecRegistry>,
    /// 共享 OpRegistry（scheduler 构造时构建一次，任务内图恢复/执行共用）。
    pub op_registry: Arc<OpRegistry>,
}

impl BatchTask {
    pub async fn run(&self, preset: &Preset) -> TaskResult {
        let start = Instant::now();
        // Decode
        let decode_result = self.registry.read(&self.source_path).await;
        let (image, mut meta) = match decode_result {
            Ok(r) => r,
            Err(e) => return TaskResult::failure(self.file_id, BatchError::Io(e), start.elapsed()),
        };
        // Apply preset：持久化图 → 可执行图 → 真实执行（见 apply_preset）
        let output = match self.apply_preset(&image, preset, &mut meta) {
            Ok(out) => out,
            Err(e) => return TaskResult::failure(self.file_id, e, start.elapsed()),
        };
        // Encode
        match self.registry.write(&self.output_path, &output, &meta).await {
            Ok(_) => {
                // 与预览路径（commands/pipeline.rs write_done）同一指纹码：
                // 每文件写盘成功后发射，日志桥/batch_status 阶段推导复用。
                tracing::info!(
                    code = "write_done",
                    file_id = %self.file_id,
                    path = %self.output_path.display(),
                    bytes = self.output_path.metadata().map(|m| m.len()).unwrap_or(0),
                    "batch output written"
                );
                TaskResult::success(
                    self.file_id,
                    (*output).clone(),
                    self.output_path.clone(),
                    meta,
                    start.elapsed(),
                )
            }
            Err(e) => TaskResult::failure(self.file_id, BatchError::Io(e), start.elapsed()),
        }
    }

    fn apply_preset(
        &self,
        image: &Arc<ImageF32>,
        preset: &Preset,
        _meta: &mut MetaDataBag,
    ) -> Result<Arc<ImageF32>, BatchError> {
        // 持久化图 → 可执行图 → 真实执行（输出 = sink 结果，非 pass-through）。
        // 注：图中若含 image.output，执行层以持 codec registry 的写盘节点替代
        // （audit F20 修复，见 execution.rs），destination 未配置时 build 期报错。
        let mut built = build_graph_from_persisted(
            &preset.graph,
            Arc::clone(image),
            &self.op_registry,
            Arc::clone(&self.registry),
        )
        .map_err(|e| BatchError::Internal(e.to_string()))?;
        let cancel = crate::CancelToken::new();
        execute_built_graph(&mut built, &cancel).map_err(|e| BatchError::Internal(e.to_string()))
    }
}
