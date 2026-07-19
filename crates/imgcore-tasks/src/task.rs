#![allow(unused_imports, unused_variables, dead_code)]
use crate::{BatchError, BatchResult};
use imgcore_buffer::ImageF32;
use imgcore_dag::DagError;
use imgcore_io::{CodecRegistry, IoError};
use imgcore_meta::MetaDataBag;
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
        // Apply preset (placeholder: just clone input)
        let output = match self.apply_preset(&image, preset, &mut meta) {
            Ok(out) => out,
            Err(e) => return TaskResult::failure(self.file_id, e, start.elapsed()),
        };
        // Encode
        match self.registry.write(&self.output_path, &output, &meta).await {
            Ok(_) => TaskResult::success(
                self.file_id,
                (*output).clone(),
                self.output_path.clone(),
                meta,
                start.elapsed(),
            ),
            Err(e) => TaskResult::failure(self.file_id, BatchError::Io(e), start.elapsed()),
        }
    }

    fn apply_preset(
        &self,
        _image: &Arc<ImageF32>,
        _preset: &Preset,
        _meta: &mut MetaDataBag,
    ) -> Result<Arc<ImageF32>, BatchError> {
        // SP1+SP2 provide DAG execution. For now, pass-through.
        // Full implementation: execute DAG nodes sequentially.
        Ok(_image.clone())
    }
}
