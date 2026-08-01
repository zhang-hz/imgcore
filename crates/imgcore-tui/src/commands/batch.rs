use crate::error::ApiResult;
use crate::events::StageInfo;
use crate::log_buffer::LogBuffer;
use crate::state::batch::{cap_history, BatchProcessParams, BatchRecord, ItemRecord};
use crate::{AppStateHandle, AppStateWrapper};
use imgcore_tasks::BatchProgress;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::atomic::Ordering;
use std::sync::Arc;
use tauri::State;
use tokio::sync::broadcast::error::TryRecvError;
use uuid::Uuid;

// ===== batch.start =====

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BatchParamsInput {
    pub concurrency: Option<u32>,
    pub retry_count: Option<u32>,
    pub retry_delay_sec: Option<u32>,
    pub on_error: Option<String>,
    pub output_dir: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BatchStartRequest {
    pub preset_id: Uuid,
    pub file_ids: Vec<Uuid>,
    pub params: Option<BatchParamsInput>,
}

fn params_from_input(input: Option<BatchParamsInput>) -> (BatchProcessParams, Option<String>) {
    let input = input.unwrap_or(BatchParamsInput {
        concurrency: None,
        retry_count: None,
        retry_delay_sec: None,
        on_error: None,
        output_dir: None,
    });
    let d = BatchProcessParams::default();
    let output_dir = input.output_dir.clone();
    let params = BatchProcessParams {
        concurrency: input.concurrency.unwrap_or(d.concurrency),
        retry_count: input.retry_count.unwrap_or(d.retry_count),
        retry_delay_sec: input.retry_delay_sec.unwrap_or(d.retry_delay_sec),
        on_error: input.on_error.unwrap_or_else(|| d.on_error.clone()),
    };
    (params, output_dir)
}

fn now_ms() -> i64 {
    crate::commands::pipeline::now_ms()
}

/// 共享调度入口（batch_start 与 batch_retry 复用）：
/// 解析 preset（nil → active_pipeline 派生）→ 构建路径 → 记录历史（running）
/// → `run().await` → 更新历史（completed/cancelled + 逐项 done/failed）。
/// run 阻塞至批处理结束是既有行为（前端轮询 batch_status）。
async fn schedule_batch(
    handle: &AppStateHandle,
    preset_id: Uuid,
    file_ids: Vec<Uuid>,
    output_dir: PathBuf,
    params: BatchProcessParams,
) -> ApiResult<Uuid> {
    let batch_id = Uuid::new_v4();

    let preset_arc: Arc<imgcore_state::Preset> = {
        let state = handle.state.read();
        if preset_id.is_nil() {
            // 前端无 preset（空串 → nil-UUID）→ 从 active_pipeline 派生（spec §9）
            let graph = state.active_pipeline.as_ref().ok_or_else(|| {
                crate::api_err!(
                    "no_active_pipeline",
                    "no active pipeline to derive preset from"
                )
            })?;
            tracing::info!(
                code = "preset_derived",
                "preset derived from active pipeline"
            );
            let now = chrono::Utc::now().timestamp();
            Arc::new(imgcore_state::Preset {
                id: Uuid::nil(),
                name: "active_pipeline".into(),
                graph: graph.clone(),
                metadata: imgcore_state::preset::PresetMetadata {
                    created_at: now,
                    updated_at: now,
                    description: String::new(),
                    icon_path: None,
                },
            })
        } else {
            state
                .presets
                .iter()
                .find(|p| p.id == preset_id)
                .cloned()
                .map(Arc::new)
                .ok_or_else(|| crate::api_err!("preset_not_found", "preset not found"))?
        }
    };

    let (paths, names): (Vec<(Uuid, PathBuf, PathBuf)>, Vec<String>) = {
        let state = handle.state.read();
        let mut paths = Vec::with_capacity(file_ids.len());
        let mut names = Vec::with_capacity(file_ids.len());
        for id in &file_ids {
            let f = state.library.file(*id).ok_or_else(|| {
                crate::api_err!("file_not_found", format!("file {} not found", id))
            })?;
            let filename = f
                .path
                .file_name()
                .and_then(|s| s.to_str())
                .unwrap_or("output")
                .to_string();
            names.push(filename.clone());
            paths.push((
                *id,
                f.path.clone(),
                PathBuf::from(&output_dir).join(filename),
            ));
        }
        (paths, names)
    };

    // 历史记录：running + 全部 queued（T4b）
    let started_at = now_ms();
    {
        let mut state = handle.state.write();
        state.batch_history.push(BatchRecord {
            batch_id,
            preset_id: preset_arc.id,
            output_dir: output_dir.clone(),
            file_ids: file_ids.clone(),
            started_at,
            state: "running".into(),
            items: file_ids
                .iter()
                .zip(names.iter())
                .map(|(fid, name)| ItemRecord {
                    file_id: *fid,
                    file_name: name.clone(),
                    status: "queued".into(),
                    error: None,
                    output_path: None,
                    retries: 0,
                })
                .collect(),
            retries: 0,
            params: params.clone(),
        });
        cap_history(&mut state.batch_history);
    }
    handle.dirty.store(true, Ordering::Release);
    let _ = handle.save().await;

    let result = handle
        .batch_scheduler
        .run(batch_id, preset_arc, paths)
        .await;

    // 历史更新：逐项 done/failed（取消 → cancelled）+ state
    {
        let mut state = handle.state.write();
        if let Some(rec) = state
            .batch_history
            .iter_mut()
            .rev()
            .find(|r| r.batch_id == batch_id)
        {
            let cancelled = result.is_err();
            let failed_ids: Vec<Uuid> = match &result {
                Ok(failed) => failed.iter().map(|(id, _)| *id).collect(),
                Err(_) => Vec::new(),
            };
            for item in &mut rec.items {
                if cancelled {
                    if item.status != "done" {
                        item.status = "cancelled".into();
                    }
                } else if failed_ids.contains(&item.file_id) {
                    item.status = "failed".into();
                } else {
                    item.status = "done".into();
                }
            }
            rec.state = if cancelled { "cancelled" } else { "completed" }.into();
        }
    }
    handle.dirty.store(true, Ordering::Release);
    let _ = handle.save().await;

    result.map_err(|e| crate::api_err!("batch_error", e.to_string()))?;
    Ok(batch_id)
}

#[tauri::command]
pub async fn batch_start(
    req: BatchStartRequest,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<Uuid> {
    let (params, output_dir) = params_from_input(req.params);
    let output_dir: PathBuf = output_dir.unwrap_or_else(|| ".".into()).into();
    schedule_batch(&wrapper.0, req.preset_id, req.file_ids, output_dir, params).await
}

#[tauri::command]
pub async fn batch_cancel(
    batch_id: Option<Uuid>,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<()> {
    let _ = batch_id;
    wrapper.0.batch_scheduler.cancel();
    Ok(())
}

#[tauri::command]
pub async fn batch_pause(
    batch_id: Option<Uuid>,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<()> {
    let _ = batch_id;
    wrapper.0.batch_scheduler.pause();
    Ok(())
}

#[tauri::command]
pub async fn batch_resume(
    batch_id: Option<Uuid>,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<()> {
    let _ = batch_id;
    wrapper.0.batch_scheduler.resume();
    Ok(())
}

#[derive(Serialize)]
pub struct BatchFullStatus {
    pub batch_id: Uuid,
    pub state: String,
    pub items: Vec<BatchItemStatus>,
    pub total: u32,
    pub done: u32,
    pub success: u32,
    pub failed: u32,
    pub started_at: Option<i64>,
    pub elapsed_sec: Option<u64>,
    pub eta_sec: Option<u64>,
    pub stages: Vec<StageInfo>,
}

#[derive(Serialize)]
pub struct BatchItemStatus {
    pub file_id: Uuid,
    pub file_name: String,
    pub status: String,
    pub progress: f32,
    pub error: Option<String>,
    pub duration_ms: Option<u64>,
}

/// ItemRecord.status（queued/processing/done/failed/cancelled）→ 前端
/// BatchItemStatus.status 联合（pending/processing/success/error，见
/// frontend/src/types/api.ts）。cancelled 归并为 error，使取消项与失败项
/// 一样渲染重试按钮（BatchQueueRow.tsx 仅识别 4 值联合）。ItemRecord 内部
/// 保持原值（持久化真相），仅 API 响应做映射。
pub fn map_item_status(status: &str) -> &'static str {
    match status {
        "processing" => "processing",
        "done" => "success",
        "failed" | "cancelled" => "error",
        // queued 及未知值 → pending
        _ => "pending",
    }
}

fn idle_status() -> BatchFullStatus {
    BatchFullStatus {
        batch_id: Uuid::nil(),
        state: "idle".into(),
        items: vec![],
        total: 0,
        done: 0,
        success: 0,
        failed: 0,
        started_at: None,
        elapsed_sec: None,
        eta_sec: None,
        stages: vec![],
    }
}

/// 4 阶段（decode→process→encode→write）状态推导：completed → 全 done 1.0；
/// running → 依最近日志 code（decode_done/op_process/encode_done/write_done）。
fn derive_stages(buffer: &LogBuffer, completed: bool) -> Vec<StageInfo> {
    let recent = buffer.recent(64);
    let saw = |code: &str| recent.iter().any(|e| e.code == code);
    let mut stages = Vec::with_capacity(4);
    for (name, code) in [
        ("decode", "decode_done"),
        ("process", "op_process"),
        ("encode", "encode_done"),
        ("write", "write_done"),
    ] {
        let done = completed || saw(code);
        stages.push(StageInfo {
            name: name.into(),
            state: if done {
                "done".into()
            } else {
                "pending".into()
            },
            progress: if done { 1.0 } else { 0.0 },
        });
    }
    stages
}

#[tauri::command]
pub async fn batch_status(
    batch_id: Option<Uuid>,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<BatchFullStatus> {
    let record = {
        let state = wrapper.0.state.read();
        match batch_id {
            Some(id) => state
                .batch_history
                .iter()
                .rev()
                .find(|r| r.batch_id == id)
                .cloned(),
            None => state.batch_history.last().cloned(),
        }
    };
    let Some(mut record) = record else {
        return Ok(idle_status());
    };

    // state 推导（决策 3）：全终态 → completed；任一 cancelled → cancelled；
    // 否则 scheduler 暂停 → paused，其余 running。
    let mut any_cancelled = false;
    let mut all_terminal = true;
    for item in &record.items {
        match item.status.as_str() {
            "cancelled" => any_cancelled = true,
            "done" | "failed" => {}
            _ => all_terminal = false,
        }
    }
    let state_str = if any_cancelled {
        "cancelled"
    } else if all_terminal {
        "completed"
    } else if wrapper.0.batch_scheduler.pause.is_paused() {
        "paused"
    } else {
        "running"
    };
    if record.state != state_str {
        let mut st = wrapper.0.state.write();
        if let Some(rec) = st
            .batch_history
            .iter_mut()
            .rev()
            .find(|r| r.batch_id == record.batch_id)
        {
            rec.state = state_str.to_string();
        }
    }
    record.state = state_str.to_string();

    let running = state_str == "running" || state_str == "paused";

    // F3：合并调度器实时进度。broadcast 新订阅者看不到订阅前消息（tokio
    // 语义），故复用持久接收器并 drain 到最新快照；仅当该 batch 正在运行且
    // 快照 batch_id 匹配时生效，否则保持 ItemRecord 推导值（batch 未运行）。
    let live: Option<BatchProgress> = {
        let mut guard = wrapper.0.progress_rx.lock();
        let rx = guard.get_or_insert_with(|| wrapper.0.batch_scheduler.progress.subscribe());
        let mut latest = None;
        loop {
            match rx.try_recv() {
                Ok(p) => latest = Some(p),
                // Lagged：接收器重置到最新，下一次 try_recv 即最新快照
                Err(TryRecvError::Lagged(_)) => continue,
                Err(TryRecvError::Empty | TryRecvError::Closed) => break,
            }
        }
        latest.filter(|p| p.batch_id == record.batch_id && running)
    };

    let mut items: Vec<BatchItemStatus> = record
        .items
        .iter()
        .map(|i| BatchItemStatus {
            file_id: i.file_id,
            file_name: i.file_name.clone(),
            status: map_item_status(&i.status).to_string(),
            progress: if i.status == "done" { 1.0 } else { 0.0 },
            error: i.error.clone(),
            // ItemRecord 无逐文件时间戳，不虚构耗时
            duration_ms: None,
        })
        .collect();
    // 实时快照逐项推导：前 done 项（原 queued/processing）→ success，当前
    // 处理项 → processing，其余 → pending。运行中失败项身份不可知（快照仅
    // 有计数），failed 计数走聚合字段。
    if let Some(p) = &live {
        for (idx, item) in items.iter_mut().enumerate() {
            if Some(item.file_id) == p.current_file {
                item.status = "processing".into();
            } else if idx < p.done {
                if item.status == "pending" || item.status == "processing" {
                    item.status = "success".into();
                    item.progress = 1.0;
                }
            } else {
                item.status = "pending".into();
            }
        }
    }
    let total = record.items.len() as u32;
    let base_success = record.items.iter().filter(|i| i.status == "done").count() as u32;
    let base_failed = record.items.iter().filter(|i| i.status == "failed").count() as u32;
    let (done, success, failed) = match &live {
        Some(p) => (p.done as u32, p.success as u32, p.failed as u32),
        None => (base_success + base_failed, base_success, base_failed),
    };

    Ok(BatchFullStatus {
        batch_id: record.batch_id,
        state: record.state,
        items,
        total,
        done,
        success,
        failed,
        started_at: Some(record.started_at),
        elapsed_sec: if running {
            Some((now_ms() - record.started_at).max(0) as u64 / 1000)
        } else {
            None
        },
        eta_sec: None,
        stages: derive_stages(&wrapper.0.log_buffer, state_str == "completed"),
    })
}

#[tauri::command]
pub async fn batch_retry(
    batch_id: Uuid,
    file_ids: Vec<Uuid>,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<Uuid> {
    // 1. 历史查找 → 无 → batch_not_found
    let record = {
        let state = wrapper.0.state.read();
        state
            .batch_history
            .iter()
            .rev()
            .find(|r| r.batch_id == batch_id)
            .cloned()
            .ok_or_else(|| crate::api_err!("batch_not_found", "batch not found"))?
    };
    // 2. 指定 file_ids（空 → 全部 failed 项）；空 → batch_retry_empty
    let selected: Vec<Uuid> = if file_ids.is_empty() {
        record
            .items
            .iter()
            .filter(|i| i.status == "failed")
            .map(|i| i.file_id)
            .collect()
    } else {
        file_ids
    };
    if selected.is_empty() {
        return Err(crate::api_err!(
            "batch_retry_empty",
            "no failed items to retry"
        ));
    }
    // 3. 任一项 retries >= 3 → batch_retry_limit（spec §9）
    for fid in &selected {
        let retries = record
            .items
            .iter()
            .find(|i| i.file_id == *fid)
            .map(|i| i.retries)
            .unwrap_or(0);
        if retries >= 3 {
            return Err(crate::api_err!(
                "batch_retry_limit",
                format!("file {} reached retry limit", fid)
            ));
        }
    }
    // 4. 用记录的 preset_id + output_dir + params 重调度
    let new_id = schedule_batch(
        &wrapper.0,
        record.preset_id,
        selected.clone(),
        record.output_dir.clone(),
        record.params.clone(),
    )
    .await?;
    // 5. 新 batch 的 retries 累积（文件级 +1，批级 +1）
    {
        let mut state = wrapper.0.state.write();
        if let Some(rec) = state
            .batch_history
            .iter_mut()
            .rev()
            .find(|r| r.batch_id == new_id)
        {
            for item in &mut rec.items {
                if let Some(old) = record.items.iter().find(|o| o.file_id == item.file_id) {
                    item.retries = old.retries + 1;
                }
            }
            rec.retries = record.retries + 1;
        }
    }
    // F2：重试计数必须持久化——否则重启后归零，batch_retry_limit 可被跨
    // 重启绕过（与 pipeline 命令相同的 dirty+save 模式）。
    wrapper.0.dirty.store(true, Ordering::Release);
    wrapper
        .0
        .save()
        .await
        .map_err(|e| crate::api_err!("save_error", e.to_string()))?;
    tracing::info!(
        code = "batch_retried",
        batch_id = %batch_id,
        new_batch_id = %new_id,
        file_count = selected.len(),
        "batch retried"
    );
    Ok(new_id)
}

#[tauri::command]
pub async fn batch_params(wrapper: State<'_, AppStateWrapper>) -> ApiResult<BatchProcessParams> {
    let state = wrapper.0.state.read();
    match state.batch_history.last() {
        Some(record) => Ok(record.params.clone()),
        None => Ok(BatchProcessParams::default()),
    }
}
