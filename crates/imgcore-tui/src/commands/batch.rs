use crate::error::ApiResult;
use crate::events::StageInfo;
use crate::log_buffer::{LogBuffer, LogEntry};
use crate::state::batch::{cap_history, BatchProcessParams, BatchRecord, ItemRecord};
use crate::{AppStateHandle, AppStateWrapper};
use imgcore_dag::persistence::PersistedGraph;
use imgcore_tasks::BatchProgress;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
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

/// src≠dst 防护：输出目录与任一源文件所在目录相同（或源文件位于输出目录
/// 内）时返回 true——批处理输出会覆盖原始照片（F23）。
/// 注：impl Trait 内联生命周期在本工具链报 E0658，改具名生命周期。
fn output_conflicts_with_sources<'a>(
    output_dir: &Path,
    mut sources: impl Iterator<Item = &'a PathBuf>,
) -> bool {
    let out = std::fs::canonicalize(output_dir).unwrap_or_else(|_| output_dir.to_path_buf());
    sources.any(|src| {
        let src_canon = std::fs::canonicalize(src).unwrap_or_else(|_| src.clone());
        src_canon.starts_with(&out)
    })
}

/// 共享调度入口（batch_start 与 batch_retry 复用）：
/// 解析 preset（nil → active_pipeline 派生，或 retry 时用记录的图快照）
/// → 构建路径 → src≠dst 防护 → 记录历史（running）→ `run().await`
/// → 更新历史（completed/cancelled + 逐项 done/failed）。
/// run 阻塞至批处理结束是既有行为（前端轮询 batch_status）。
#[allow(clippy::too_many_arguments)]
async fn schedule_batch(
    handle: &AppStateHandle,
    preset_id: Uuid,
    file_ids: Vec<Uuid>,
    output_dir: PathBuf,
    params: BatchProcessParams,
    preset_graph: Option<PersistedGraph>,
) -> ApiResult<Uuid> {
    let batch_id = Uuid::new_v4();

    let preset_arc: Arc<imgcore_state::Preset> = {
        let state = handle.state.read();
        if preset_id.is_nil() {
            // 前端无 preset（空串 → nil-UUID）→ 从 active_pipeline 派生
            //（spec §9）；batch_retry 传入调度时记录的图快照，保证重派生
            // 与原始批次一致（F13-6，不取调用时刻的 active_pipeline）。
            let graph = match preset_graph {
                Some(g) => g,
                None => state.active_pipeline.clone().ok_or_else(|| {
                    crate::api_err!(
                        "no_active_pipeline",
                        "no active pipeline to derive preset from"
                    )
                })?,
            };
            tracing::info!(
                code = "preset_derived",
                "preset derived from active pipeline"
            );
            let now = chrono::Utc::now().timestamp();
            Arc::new(imgcore_state::Preset {
                id: Uuid::nil(),
                name: "active_pipeline".into(),
                graph,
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

    // F23：src≠dst 防护——输出目录与任一源目录相同（或源文件在输出目录内）
    // 时拒绝，防止处理结果覆盖原始照片。
    if output_conflicts_with_sources(&output_dir, paths.iter().map(|(_, src, _)| src)) {
        return Err(crate::api_err!(
            "batch_output_conflict",
            "output directory must not be the same as, or contain, source files"
        ));
    }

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
            finished_at: None,
            preset_graph: Some(preset_arc.graph.clone()),
        });
        cap_history(&mut state.batch_history);
    }
    handle.dirty.store(true, Ordering::Release);
    // 审计 F18：批历史（running）持久化失败不再静默吞掉——记录 error 日志；
    // dirty 已置位且保持（save 成功后由 auto-save 清位），下次 tick 重试。
    // 此处不向调用方返回错误：调度本身已在内存完成，报错会让前端误以为
    // 批次未开始（P0-A 语义：未落盘变更由 dirty + auto-save 兜底）。
    if let Err(e) = handle.save().await {
        tracing::error!(
            code = "batch_history_save_failed",
            phase = "pre_run",
            batch_id = %batch_id,
            error = %e,
            "批历史持久化失败，dirty 保持待 auto-save 重试"
        );
    }

    let result = handle
        .batch_scheduler
        .run(batch_id, preset_arc, paths, &params)
        .await;

    // 历史更新：逐项 done/failed（取消 → done 保留 + 其余 cancelled）+ state。
    // 取消结果分类修正（F13-9）：仅真实取消标记 cancelled——调度层错误
    //（AlreadyRunning/Internal）归为 error，不再伪装成 cancelled。
    {
        let mut state = handle.state.write();
        if let Some(rec) = state
            .batch_history
            .iter_mut()
            .rev()
            .find(|r| r.batch_id == batch_id)
        {
            match &result {
                Ok(outcome) => {
                    let failed_ids: Vec<Uuid> =
                        outcome.failed.iter().map(|(id, _)| *id).collect();
                    let done_ids: Vec<Uuid> = outcome.done.clone();
                    for item in &mut rec.items {
                        if outcome.cancelled {
                            // 取消：已完成项（取消前写出，输出保留）保持 done；
                            // 失败项 failed；其余（未启动/在途）→ cancelled
                            if done_ids.contains(&item.file_id) {
                                item.status = "done".into();
                            } else if failed_ids.contains(&item.file_id) {
                                item.status = "failed".into();
                            } else {
                                item.status = "cancelled".into();
                            }
                        } else if failed_ids.contains(&item.file_id) {
                            item.status = "failed".into();
                        } else {
                            item.status = "done".into();
                        }
                        if let Some((_, err)) =
                            outcome.failed.iter().find(|(id, _)| *id == item.file_id)
                        {
                            item.error = Some(err.clone());
                        }
                    }
                    rec.state = if outcome.cancelled {
                        "cancelled"
                    } else {
                        "completed"
                    }
                    .into();
                }
                Err(e) => {
                    // 调度层错误（非取消）：逐项 failed + 批次 state=error
                    //（前端 BatchFullStatus.state 联合含 error）。
                    for item in &mut rec.items {
                        if item.status != "done" {
                            item.status = "failed".into();
                            item.error = Some(e.to_string());
                        }
                    }
                    rec.state = "error".into();
                }
            }
            rec.finished_at = Some(now_ms());
        }
    }
    handle.dirty.store(true, Ordering::Release);
    // 审计 F18：批结果（completed/cancelled/error + 逐项状态）持久化失败
    // 不再静默——记录 error 日志；dirty 保持，auto-save 重试（P0-A）。
    if let Err(e) = handle.save().await {
        tracing::error!(
            code = "batch_history_save_failed",
            phase = "post_run",
            batch_id = %batch_id,
            error = %e,
            "批结果持久化失败，dirty 保持待 auto-save 重试"
        );
    }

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
    schedule_batch(&wrapper.0, req.preset_id, req.file_ids, output_dir, params, None).await
}

#[tauri::command]
pub async fn batch_cancel(
    batch_id: Option<Uuid>,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<()> {
    if wrapper.0.batch_scheduler.cancel(batch_id) {
        Ok(())
    } else if batch_id.is_some() {
        // 指定 batch_id 但非运行中批次 → 明确错误（F09：按批次控制契约）
        Err(crate::api_err!(
            "batch_not_running",
            "batch is not running (or batch_id does not match the active batch)"
        ))
    } else {
        // 未指定且无运行批次：no-op 并记录日志
        tracing::info!(code = "batch_cancel_noop", "no running batch to cancel");
        Ok(())
    }
}

#[tauri::command]
pub async fn batch_pause(
    batch_id: Option<Uuid>,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<()> {
    if wrapper.0.batch_scheduler.pause(batch_id) {
        Ok(())
    } else if batch_id.is_some() {
        Err(crate::api_err!(
            "batch_not_running",
            "batch is not running (or batch_id does not match the active batch)"
        ))
    } else {
        tracing::info!(code = "batch_pause_noop", "no running batch to pause");
        Ok(())
    }
}

#[tauri::command]
pub async fn batch_resume(
    batch_id: Option<Uuid>,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<()> {
    if wrapper.0.batch_scheduler.resume(batch_id) {
        Ok(())
    } else if batch_id.is_some() {
        Err(crate::api_err!(
            "batch_not_running",
            "batch is not running (or batch_id does not match the active batch)"
        ))
    } else {
        tracing::info!(code = "batch_resume_noop", "no running batch to resume");
        Ok(())
    }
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
/// running → 依本批次日志 code（write_done；decode_done/op_process/
/// encode_done 保留兼容位）。
///
/// F13-8：阶段证据按 batch_id 过滤——并发预览（batch_id=None）与前一批次
/// 日志（batch_id 不同）不污染当前批次阶段。
///
/// pub：main.rs batch_progress 桥复用（事件载荷 stages 与 batch_status
/// 同源——F10 修复，不再下发空 stages 数组）。
pub fn derive_stages(buffer: &LogBuffer, batch_id: Uuid, completed: bool) -> Vec<StageInfo> {
    let recent = buffer.recent(64);
    let batch_logs: Vec<&LogEntry> = recent
        .iter()
        .filter(|e| e.batch_id == Some(batch_id))
        .collect();
    let saw = |code: &str| batch_logs.iter().any(|e| e.code == code);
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

    // state 推导（决策 3）：终态（completed/cancelled/error）保持记录值；
    // 运行态：任一 cancelled → cancelled；全终态 → completed；否则
    // scheduler 暂停 → paused，其余 running。
    let mut any_cancelled = false;
    let mut all_terminal = true;
    for item in &record.items {
        match item.status.as_str() {
            "cancelled" => any_cancelled = true,
            "done" | "failed" => {}
            _ => all_terminal = false,
        }
    }
    let state_str = match record.state.as_str() {
        "completed" | "cancelled" | "error" => record.state.clone(),
        _ => {
            if any_cancelled {
                "cancelled"
            } else if all_terminal {
                "completed"
            } else if wrapper.0.batch_scheduler.is_paused(Some(record.batch_id)) {
                "paused"
            } else {
                "running"
            }
            .to_string()
        }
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
    // F13-7：实时快照按 file_id 逐项真实标注（并行完成顺序与索引无关，
    // 索引序推导在并发下把失败项标成 success、已完结项标成 processing）。
    if let Some(p) = &live {
        let mut status_map: HashMap<Uuid, &str> = HashMap::new();
        for fs in &p.item_statuses {
            status_map.insert(fs.file_id, fs.status.as_str());
        }
        for item in items.iter_mut() {
            // get() 返回 Option<&&str>，copied() 还原为 Option<&str> 匹配字面量
            match status_map.get(&item.file_id).copied() {
                Some("done") => {
                    item.status = "success".into();
                    item.progress = 1.0;
                }
                Some("failed") => item.status = "error".into(),
                _ => {
                    if Some(item.file_id) == p.current_file {
                        item.status = "processing".into();
                    } else {
                        item.status = "pending".into();
                    }
                }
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

    // F13-10：elapsed 批结束后保留（finished_at 记录），ETA 仅运行中做
    // 简单线性外推（已完成/总文件数与耗时）。
    let elapsed_ms = record.finished_at.unwrap_or_else(now_ms) - record.started_at;
    let elapsed_sec = elapsed_ms.max(0) as u64 / 1000;
    let eta_sec = if running && done > 0 && done < total {
        let per_file = (elapsed_ms.max(1) as f64) / (done as f64);
        Some((per_file * (total - done) as f64 / 1000.0) as u64)
    } else {
        None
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
        elapsed_sec: Some(elapsed_sec),
        eta_sec,
        stages: derive_stages(
            &wrapper.0.log_buffer,
            record.batch_id,
            state_str == "completed",
        ),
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
    // 4. 用记录的 preset_id + output_dir + params 重调度；派生批（preset_id
    //    = nil）用调度时记录的图快照（F13-6），而非调用时刻的 active_pipeline。
    let new_id = schedule_batch(
        &wrapper.0,
        record.preset_id,
        selected.clone(),
        record.output_dir.clone(),
        record.params.clone(),
        record.preset_graph.clone(),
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

// ===== 单元测试（纯逻辑：src≠dst 防护 / 阶段推导批次过滤） =====

#[cfg(test)]
mod tests {
    use super::*;
    use crate::log_buffer::LogLevel;

    #[test]
    fn output_conflict_detects_same_dir_and_nested() {
        let base = std::env::temp_dir().join(format!("imgcore-conflict-{}", std::process::id()));
        let dir = base.join("out");
        std::fs::create_dir_all(&dir).unwrap();
        let src = dir.join("a.png");
        std::fs::write(&src, b"x").unwrap();

        // 输出目录 == 源目录 → 冲突（处理结果会覆盖原始照片）
        assert!(output_conflicts_with_sources(&dir, std::iter::once(&src)));
        // 源文件位于输出目录内（输出目录是源目录的上级）→ 冲突
        let parent = base.join("out2");
        std::fs::create_dir_all(&parent).unwrap();
        let nested_src = parent.join("sub").join("b.png");
        std::fs::create_dir_all(parent.join("sub")).unwrap();
        std::fs::write(&nested_src, b"y").unwrap();
        assert!(output_conflicts_with_sources(&parent, std::iter::once(&nested_src)));
        // 不同目录 → 无冲突
        let other = base.join("other");
        std::fs::create_dir_all(&other).unwrap();
        let src2 = other.join("c.png");
        std::fs::write(&src2, b"z").unwrap();
        assert!(!output_conflicts_with_sources(&dir, std::iter::once(&src2)));
        std::fs::remove_dir_all(&base).ok();
    }

    #[test]
    fn derive_stages_filters_by_batch_id() {
        // 前一批次与并发预览日志不得污染当前批次阶段
        let buf = LogBuffer::new(512);
        let batch_id = Uuid::new_v4();
        let other_id = Uuid::new_v4();
        let entry = |code: &str, bid: Option<Uuid>| LogEntry {
            ts: 1,
            level: LogLevel::Info,
            code: code.into(),
            message: "m".into(),
            batch_id: bid,
            file_id: None,
            execution_id: None,
            node_id: None,
            duration_ms: None,
        };
        // 本批次 write_done
        buf.push(entry("write_done", Some(batch_id)));
        // 并发预览（无 batch_id）与其他批次（不同 batch_id）的 write_done
        buf.push(entry("write_done", None));
        buf.push(entry("write_done", Some(other_id)));

        let stages = derive_stages(&buf, batch_id, false);
        // write 阶段完成，且仅由本批次日志驱动
        let write = stages.iter().find(|s| s.name == "write").unwrap();
        assert_eq!(write.state, "done");
        assert_eq!(write.progress, 1.0);
        // decode 等无本批次证据 → pending（即使全局环有其他活动）
        for name in ["decode", "process", "encode"] {
            let st = stages.iter().find(|s| s.name == name).unwrap();
            assert_eq!(st.state, "pending", "{name} 不应被跨批次日志污染");
        }
        // completed → 全 done
        let completed = derive_stages(&buf, batch_id, true);
        assert!(completed.iter().all(|s| s.state == "done"));
    }
}
