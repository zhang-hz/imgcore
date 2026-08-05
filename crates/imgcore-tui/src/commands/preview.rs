use crate::api_err;
use crate::commands::pipeline::{finish_pipeline_run, render_pipeline_for_file};
use crate::error::ApiResult;
use crate::{AppStateHandle, AppStateWrapper};
use imgcore_dag::persistence::PersistedGraph;
use imgcore_tasks::CancelToken;
use serde::Serialize;
use std::collections::HashMap;
use std::sync::OnceLock;
use tauri::{Manager, State};
use uuid::Uuid;

static RENDER_STATES: OnceLock<std::sync::Mutex<HashMap<Uuid, PreviewStatus>>> = OnceLock::new();

/// 渲染取消令牌注册表（preview_request 与 pipeline_execute 共用）。
/// 条目携带任务类型：新 preview_request 的取代逻辑仅取消 Preview 类型
/// （audit 2026-08-03 medium——preview 不得静默取消在途 pipeline_execute）。
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum RenderKind {
    Preview,
    Execute,
}

static RENDER_CANCELS: OnceLock<std::sync::Mutex<HashMap<Uuid, (CancelToken, RenderKind)>>> =
    OnceLock::new();

/// 渲染条目容量上限（防御性封顶；正常路径每次新请求即清空旧条目）。
const RENDER_ENTRY_CAP: usize = 64;

fn render_states() -> &'static std::sync::Mutex<HashMap<Uuid, PreviewStatus>> {
    RENDER_STATES.get_or_init(|| std::sync::Mutex::new(HashMap::new()))
}

fn render_cancels() -> &'static std::sync::Mutex<HashMap<Uuid, (CancelToken, RenderKind)>> {
    RENDER_CANCELS.get_or_init(|| std::sync::Mutex::new(HashMap::new()))
}

#[derive(Serialize, Clone)]
pub struct PreviewStatus {
    pub state: String,
    pub progress: Option<f32>,
    pub image_id: Option<Uuid>,
    pub error: Option<String>,
}

// ===== 核心逻辑（不依赖 tauri，可单测）=====

/// 解析本次预览使用的管线图（audit P0-E-1）：`Some(preset_id)` → 按指定
/// preset 渲染；`None` → 保持 active_pipeline 语义。
/// 返回 `(错误码, 消息)` 供命令层映射 ApiResult。
pub(crate) fn resolve_preview_pipeline(
    state: &imgcore_state::AppState,
    pipeline_id: Option<Uuid>,
) -> Result<PersistedGraph, (&'static str, String)> {
    match pipeline_id {
        Some(pid) => state
            .presets
            .iter()
            .find(|p| p.id == pid)
            .map(|p| p.graph.clone())
            .ok_or(("preset_not_found", format!("pipeline {pid} not found"))),
        None => state
            .active_pipeline
            .clone()
            .ok_or(("graph_empty", "no active pipeline to render".into())),
    }
}

/// 注册渲染的取消令牌（pipeline_execute 亦注册——但取代逻辑按类型隔离）。
pub(crate) fn register_render_cancel(render_id: Uuid, cancel: CancelToken, kind: RenderKind) {
    if let Ok(mut cancels) = render_cancels().lock() {
        cancels.insert(render_id, (cancel, kind));
    }
}

/// 注销渲染的取消令牌（任务完成/清理路径）。
pub(crate) fn unregister_render_cancel(render_id: Uuid) {
    if let Ok(mut cancels) = render_cancels().lock() {
        cancels.remove(&render_id);
    }
}

/// 取代判定（audit 2026-08-03 medium）：仅当前渲染为 Preview 类型时
/// 才可被新 preview_request 取代——Execute 类型条目不受影响。
fn is_supersedable(
    cancels: &HashMap<Uuid, (CancelToken, RenderKind)>,
    current_id: Option<Uuid>,
) -> bool {
    matches!(
        current_id.and_then(|id| cancels.get(&id).map(|(_, kind)| kind)),
        Some(RenderKind::Preview)
    )
}

/// 取代旧渲染：置位旧 Preview 渲染（若在注册表中）的取消信号。
/// 在途 pipeline_execute 不被取消（audit medium）；其完成回调在已被新
/// preview 取代时只 emit 完成事件、不覆写状态槽（final review ①）。
fn supersede_current_render(handle: &AppStateHandle) {
    let old_id = handle.pipeline_state.read().execution_id;
    if let Some(old_id) = old_id {
        if let Ok(cancels) = render_cancels().lock() {
            if is_supersedable(&cancels, Some(old_id)) {
                if let Some((token, _)) = cancels.get(&old_id) {
                    token.cancel();
                }
            }
        }
    }
}

/// 预览渲染启动核心（audit P0-E-1/3/4/5：generation 隔离取代旧请求）：
/// ①置位旧执行取消信号；②注册新渲染条目与取消令牌（终态条目保留到被
/// 下一次请求清理——preview_status 可观测 done/error/cancelled）；
/// ③pipeline_state 置 running 并登记新 render_id（旧完成回调因此失配）。
pub(crate) fn preview_start_render(
    handle: &AppStateHandle,
    render_id: Uuid,
    cancel: CancelToken,
) -> Result<(), String> {
    supersede_current_render(handle);
    {
        let mut states = render_states()
            .lock()
            .map_err(|e| format!("render states lock poisoned: {e}"))?;
        // 终态条目保留到被下一次请求清理（audit P0-E-2）；容量上限防御。
        states.clear();
        states.insert(
            render_id,
            PreviewStatus {
                state: "rendering".into(),
                progress: Some(0.0),
                image_id: None,
                error: None,
            },
        );
        let mut cancels = render_cancels()
            .lock()
            .map_err(|e| format!("render cancels lock poisoned: {e}"))?;
        cancels.insert(render_id, (cancel.clone(), RenderKind::Preview));
        while cancels.len() > RENDER_ENTRY_CAP {
            if let Some(k) = cancels.keys().next().copied() {
                cancels.remove(&k);
            } else {
                break;
            }
        }
    }
    {
        let mut ps = handle.pipeline_state.write();
        ps.state = "running".into();
        ps.execution_id = Some(render_id);
        ps.started_at = Some(crate::commands::pipeline::now_ms());
        ps.finished_at = None;
        ps.error_summary = None;
    }
    Ok(())
}

/// preview_cancel 核心（audit P0-E-3 真取消 + P0-E-2 终态可观测）：
/// ①置位取消令牌——渲染链各层与算子内检查该信号，任务因取消终止；
/// ②条目终态标注 cancelled（保留供 preview_status 观测，不删除）；
/// ③若取消的是当前执行，复位 pipeline_state 为 idle——取消的任务不写
/// 终态（finish_pipeline_run 遇取消静默），由这里复位状态机，避免
/// stuck running 阻塞后续 pipeline_execute / preview_status。
/// 返回是否存在该渲染（None 语义与旧 render_not_found 一致）。
pub(crate) fn cancel_render(handle: &AppStateHandle, render_id: Uuid) -> Result<bool, String> {
    let mut found = false;
    if let Ok(mut cancels) = render_cancels().lock() {
        if let Some((token, _)) = cancels.get_mut(&render_id) {
            token.cancel();
            found = true;
        }
    }
    if let Ok(mut states) = render_states().lock() {
        if let Some(status) = states.get_mut(&render_id) {
            found = true;
            // 仅渲染中条目标注 cancelled；已终态（done/error）保持原样
            if status.state == "rendering" {
                status.state = "cancelled".into();
            }
        }
    }
    if found {
        let mut ps = handle.pipeline_state.write();
        if ps.execution_id == Some(render_id) {
            ps.state = "idle".into();
            ps.execution_id = None;
            ps.started_at = None;
            ps.finished_at = None;
            ps.error_summary = None;
        }
        Ok(true)
    } else {
        Ok(false)
    }
}

// ===== Tauri 命令（薄封装：核心逻辑 + emit）=====

#[tauri::command]
pub async fn preview_request(
    file_id: Uuid,
    pipeline_id: Option<Uuid>,
    app: tauri::AppHandle,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<Uuid> {
    // 校验文件存在（现有逻辑保留）
    let file_path = {
        let state = wrapper.0.state.read();
        state
            .library
            .file(file_id)
            .ok_or_else(|| api_err!("file_not_found", format!("file {} not found", file_id)))?
            .path
            .clone()
    };
    // 解析目标管线图（audit P0-E-1）：Some(preset_id) → 按指定管线渲染；
    // None → 保持 active_pipeline 语义。
    let pipeline = {
        let state = wrapper.0.state.read();
        resolve_preview_pipeline(&state, pipeline_id)
            .map_err(|(code, msg)| api_err!(code, msg))?
    };
    if pipeline.nodes.is_empty() {
        return Err(api_err!("graph_empty", "pipeline graph is empty"));
    }

    let render_id = Uuid::new_v4();
    let cancel = CancelToken::new();
    // 取代旧渲染 + 注册（取消令牌贯穿渲染链；旧任务完成回调静默）
    preview_start_render(&wrapper.0, render_id, cancel.clone())
        .map_err(|e| api_err!("internal_error", e))?;

    // spec §16：事件体附带日志增量（与 pipeline_execute 同一 helper）
    wrapper
        .0
        .emit_preview_updated(&app, Uuid::nil(), file_id, "recomputing", None);

    // 与 pipeline_execute 相同的真实执行路径（共享辅助函数；取消令牌贯穿）
    let handle = wrapper.0.clone();
    let cache_dir = app
        .path()
        .app_data_dir()
        .map_err(|e| api_err!("internal_error", format!("app data dir: {e}")))?;
    let rid = render_id;
    tokio::spawn(async move {
        let result = render_pipeline_for_file(
            handle.clone(),
            file_id,
            file_path,
            rid,
            pipeline,
            cancel.clone(),
            cache_dir,
        )
        .await;
        // 渲染条目终态（取消任务的条目由 preview_cancel 标注 cancelled，
        // 此处不覆盖）；终态条目保留供 preview_status 观测（audit P0-E-2）。
        if let Ok(mut states) = render_states().lock() {
            if let Some(status) = states.get_mut(&rid) {
                if status.state == "rendering" {
                    match &result {
                        Ok(_) => {
                            status.state = "done".into();
                            status.progress = Some(1.0);
                            status.image_id = Some(file_id);
                        }
                        Err(e) => {
                            status.state = "error".into();
                            status.error = Some(e.message.clone());
                        }
                    }
                }
            }
        }
        // 完成回调：取消 → 静默（不 emit 完成事件）；过期 → 不覆写状态、
        // 不 emit（audit P0-E-3/4）。
        finish_pipeline_run(
            handle.clone(),
            file_id,
            rid,
            cancel.clone(),
            RenderKind::Preview,
            result,
            |h, fid, status, url| {
                h.emit_preview_updated(&app, Uuid::nil(), fid, status, url);
            },
        );
        unregister_render_cancel(rid);
    });

    Ok(render_id)
}

#[tauri::command]
pub async fn preview_status(render_id: Uuid) -> ApiResult<PreviewStatus> {
    let states = render_states().lock().map_err(|e| {
        api_err!(
            "internal_error",
            format!("render states lock poisoned: {e}")
        )
    })?;
    states.get(&render_id).cloned().ok_or_else(|| {
        api_err!(
            "render_not_found",
            format!("render {} not found", render_id)
        )
    })
}

#[tauri::command]
pub async fn preview_cancel(
    render_id: Uuid,
    wrapper: State<'_, AppStateWrapper>,
) -> ApiResult<()> {
    // 真取消：置位取消令牌（渲染链感知并中止）；条目以 cancelled 终态保留；
    // 取消的是当前执行则复位 pipeline_state。
    if cancel_render(&wrapper.0, render_id).map_err(|e| api_err!("internal_error", e))? {
        Ok(())
    } else {
        Err(api_err!(
            "render_not_found",
            format!("render {} not found", render_id)
        ))
    }
}

// ===== 单元测试（不依赖 tauri：直接驱动核心逻辑 + 注入 emit 回调）=====

#[cfg(test)]
mod tests {
    use super::*;
    use crate::commands::pipeline::begin_pipeline_execution;
    use imgcore_dag::persistence::{PersistedGraph, PersistedNode};
    use std::sync::Arc;

    /// 构造测试句柄（临时状态文件 + 空库/空管线）。
    fn test_handle() -> Arc<AppStateHandle> {
        let dir = tempfile::tempdir().unwrap();
        let handle = Arc::new(AppStateHandle::new(dir.path().join("state.json")));
        handle
    }

    /// RENDER_STATES / RENDER_CANCELS 是进程级全局注册表（与 tauri 运行时
    /// 一致），并行测试会互相 clear 条目/置位令牌 → 涉注册表测试须串行。
    /// 用全局互斥锁串行化；锁毒化时取回内部值继续（其他测试崩溃的残留）。
    fn global_registry_guard() -> std::sync::MutexGuard<'static, ()> {
        static TEST_GLOBAL_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
        TEST_GLOBAL_LOCK.lock().unwrap_or_else(|p| p.into_inner())
    }

    /// 记录 emit 事件的桩回调（审计验收：取消后无 ok 事件）。
    fn emit_log() -> (
        Arc<std::sync::Mutex<Vec<(Uuid, String, Option<String>)>>>,
        impl Fn(&AppStateHandle, Uuid, &str, Option<String>),
    ) {
        let log: Arc<std::sync::Mutex<Vec<(Uuid, String, Option<String>)>>> =
            Arc::new(std::sync::Mutex::new(Vec::new()));
        let log2 = Arc::clone(&log);
        (
            log,
            move |_h: &AppStateHandle, fid: Uuid, status: &str, url: Option<String>| {
                log2.lock().unwrap().push((fid, status.into(), url));
            },
        )
    }

    fn ok_result(path: &str) -> ApiResult<(Uuid, String)> {
        Ok((Uuid::new_v4(), path.to_string()))
    }

    /// 验收 4：preview_status 终态可观测——done 条目保留而非立即删除。
    #[test]
    fn terminal_status_observable_after_done() {
        let _serial = global_registry_guard();
        let handle = test_handle();
        let rid = Uuid::new_v4();
        let cancel = CancelToken::new();
        preview_start_render(&handle, rid, cancel.clone()).unwrap();

        // 模拟渲染完成：条目终态 done + 完成回调写状态
        {
            let mut states = render_states().lock().unwrap();
            let s = states.get_mut(&rid).unwrap();
            s.state = "done".into();
            s.progress = Some(1.0);
            s.image_id = Some(Uuid::new_v4());
        }
        let (log, emit) = emit_log();
        finish_pipeline_run(
            Arc::clone(&handle),
            Uuid::new_v4(),
            rid,
            cancel,
            RenderKind::Preview,
            ok_result("/tmp/x.png"),
            emit,
        );
        // 状态已 done
        assert_eq!(handle.pipeline_state.read().state, "done");
        // 条目仍在（preview_status 可观测，而非 render_not_found）
        let states = render_states().lock().unwrap();
        assert_eq!(states.get(&rid).unwrap().state, "done");
        // 且 emit 了 ok 事件（PreviewUpdatedPayload 成功状态为 'ok'——
        // P2-A 修复：旧值 'done' 不在前端联合类型中）
        let log = log.lock().unwrap();
        assert_eq!(log.len(), 1);
        assert_eq!(log[0].1, "ok");
        drop(states);
        drop(log);

        // 下一次请求清理旧条目（audit P0-E-2：保留到被下次 request 覆盖/清理）
        let rid2 = Uuid::new_v4();
        preview_start_render(&handle, rid2, CancelToken::new()).unwrap();
        let states = render_states().lock().unwrap();
        assert!(states.get(&rid).is_none(), "旧条目应被下一次请求清理");
        assert_eq!(states.get(&rid2).unwrap().state, "rendering");
    }

    /// 验收 1：取消置位令牌 → 任务完成回调静默（不写状态、不 emit）。
    #[test]
    fn cancel_suppresses_completion_and_events() {
        let _serial = global_registry_guard();
        let handle = test_handle();
        let rid = Uuid::new_v4();
        let cancel = CancelToken::new();
        preview_start_render(&handle, rid, cancel.clone()).unwrap();

        // preview_cancel：置位令牌 + 条目 cancelled + 当前执行复位 idle
        assert!(cancel_render(&handle, rid).unwrap());
        assert!(cancel.is_cancelled(), "取消必须置位取消令牌（渲染链感知）");
        assert_eq!(handle.pipeline_state.read().state, "idle");
        assert_eq!(handle.pipeline_state.read().execution_id, None);
        {
            let states = render_states().lock().unwrap();
            assert_eq!(states.get(&rid).unwrap().state, "cancelled");
        }

        // 任务完成回调（模拟旧渲染最终返回 Ok）→ 因取消静默：
        let (log, emit) = emit_log();
        finish_pipeline_run(
            Arc::clone(&handle),
            Uuid::new_v4(),
            rid,
            cancel,
            RenderKind::Preview,
            ok_result("/tmp/x.png"),
            emit,
        );
        assert_eq!(
            handle.pipeline_state.read().state,
            "idle",
            "取消任务不得把 pipeline_state 置 done"
        );
        assert_eq!(handle.pipeline_state.read().execution_id, None);
        assert!(
            log.lock().unwrap().is_empty(),
            "取消后不得 emit 完成事件"
        );
    }

    /// 验收 2：过期完成回调不覆写状态、不 emit（新旧渲染竞态）。
    #[test]
    fn stale_completion_does_not_overwrite() {
        let _serial = global_registry_guard();
        let handle = test_handle();
        // 旧渲染 A 启动
        let old_id = Uuid::new_v4();
        preview_start_render(&handle, old_id, CancelToken::new()).unwrap();
        // 新渲染 B 取代 A（generation 隔离）
        let new_id = Uuid::new_v4();
        preview_start_render(&handle, new_id, CancelToken::new()).unwrap();
        assert_eq!(handle.pipeline_state.read().execution_id, Some(new_id));

        // A 的完成回调迟到：不覆写状态、不 emit
        let (log, emit) = emit_log();
        finish_pipeline_run(
            Arc::clone(&handle),
            Uuid::new_v4(),
            old_id,
            CancelToken::new(),
            RenderKind::Preview,
            ok_result("/tmp/stale.png"),
            emit,
        );
        let ps = handle.pipeline_state.read();
        assert_eq!(
            ps.execution_id, Some(new_id),
            "过期结果不得覆写当前执行状态"
        );
        assert_ne!(ps.state, "done", "过期结果不得置 done");
        assert!(log.lock().unwrap().is_empty(), "过期结果不得 emit");
        drop(ps);

        // B 正常完成 → done + ok 事件
        let (log2, emit2) = emit_log();
        finish_pipeline_run(
            Arc::clone(&handle),
            Uuid::new_v4(),
            new_id,
            CancelToken::new(),
            RenderKind::Preview,
            ok_result("/tmp/new.png"),
            emit2,
        );
        assert_eq!(handle.pipeline_state.read().state, "done");
        let log2 = log2.lock().unwrap();
        assert_eq!(log2.len(), 1);
        assert_eq!(log2[0].1, "ok");
    }

    /// 验收 3：pipeline_execute 并发守卫——running 时拒绝。
    #[test]
    fn execute_rejects_concurrent_running() {
        let handle = test_handle();
        let eid = Uuid::new_v4();
        begin_pipeline_execution(&handle, eid).unwrap();
        // 第二次启动（无论 preview 还是 execute 占用）→ 拒绝
        let err = begin_pipeline_execution(&handle, Uuid::new_v4()).unwrap_err();
        assert!(err.contains("already running"), "错误应明确说明并发被拒: {err}");
        // 复位 idle（preview_cancel 对当前执行复位的等价物）→ 可再次启动
        {
            let mut ps = handle.pipeline_state.write();
            ps.state = "idle".into();
            ps.execution_id = None;
            ps.started_at = None;
            ps.finished_at = None;
            ps.error_summary = None;
        }
        begin_pipeline_execution(&handle, Uuid::new_v4()).unwrap();
    }

    /// preview_request 按 pipeline_id 渲染指定管线（audit P0-E-1）：
    /// active_pipeline 为空、preset 非空 → 指定 preset 可渲染；None → 仍走
    /// active_pipeline（空 → graph_empty）。
    #[test]
    fn preview_resolves_pipeline_id() {
        let handle = test_handle();
        // 空 active_pipeline + 一个非空 preset
        let preset_id = Uuid::new_v4();
        let mut graph = PersistedGraph::default();
        graph.nodes.push(PersistedNode {
            id: Uuid::new_v4(),
            op_id: "image.exposure".into(),
            params: serde_json::json!({}),
            label: None,
            enabled: true,
            position: None,
        });
        {
            let mut state = handle.state.write();
            let mut preset = imgcore_state::Preset::new("test", graph.clone());
            preset.id = preset_id;
            state.presets.push(preset);
        }
        // Some(preset_id) → 解析到 preset 图（非空 → 启动成功）
        let state = handle.state.read();
        let resolved = resolve_preview_pipeline(&state, Some(preset_id)).unwrap();
        assert_eq!(resolved.nodes.len(), 1);
        // None → active_pipeline（空 → graph_empty 语义由命令层处理）
        assert!(state.active_pipeline.is_none());
        let (code, _) = resolve_preview_pipeline(&state, None).unwrap_err();
        assert_eq!(code, "graph_empty");
        // 未知 preset → preset_not_found
        let (code, _) = resolve_preview_pipeline(&state, Some(Uuid::new_v4())).unwrap_err();
        assert_eq!(code, "preset_not_found");
    }

    /// 取代语义：新 preview_request 置位旧渲染令牌（旧任务将被中止）。
    #[test]
    fn new_preview_cancels_previous_render() {
        let _serial = global_registry_guard();
        let handle = test_handle();
        let old_id = Uuid::new_v4();
        let old_cancel = CancelToken::new();
        preview_start_render(&handle, old_id, old_cancel.clone()).unwrap();
        let new_id = Uuid::new_v4();
        preview_start_render(&handle, new_id, CancelToken::new()).unwrap();
        assert!(
            old_cancel.is_cancelled(),
            "新请求必须置位旧渲染的取消令牌"
        );
        // 旧渲染条目已被清理（终态保留到被下次请求清理）
        let states = render_states().lock().unwrap();
        assert!(states.get(&old_id).is_none());
        assert!(states.get(&new_id).is_some());
    }

    /// audit 2026-08-03 medium：新 preview_request 不得静默取消在途
    /// pipeline_execute——取代判定仅对 Preview 类型成立。
    #[test]
    fn supersede_only_cancels_preview_kind() {
        let exec_id = Uuid::new_v4();
        let preview_id = Uuid::new_v4();
        let mut cancels: HashMap<Uuid, (CancelToken, RenderKind)> = HashMap::new();
        cancels.insert(exec_id, (CancelToken::new(), RenderKind::Execute));
        cancels.insert(preview_id, (CancelToken::new(), RenderKind::Preview));

        // 当前执行为 Execute → 不可取代
        assert!(!is_supersedable(&cancels, Some(exec_id)));
        // 当前执行为 Preview → 可取代
        assert!(is_supersedable(&cancels, Some(preview_id)));
        // 未知 id / 无当前执行 → 不可取代
        assert!(!is_supersedable(&cancels, Some(Uuid::new_v4())));
        assert!(!is_supersedable(&cancels, None));
    }
}
