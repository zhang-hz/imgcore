// imgcore-tui — Tauri 2 binary entrypoint.
// Requires the `tauri-backend` feature; without it prints a helpful error.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    #[cfg(feature = "tauri-backend")]
    {
        use std::path::PathBuf;
        use std::sync::Arc;
        use tauri::Manager;
        use tracing_subscriber::util::SubscriberInitExt;

        let (subscriber, log_buffer) =
            imgcore_tui::logging::init_logging("dev").expect("init logging");
        subscriber.init();
        tracing::info!("Logging initialized (env: dev)");

        let rt = imgcore_tui::runtime::runtime();
        let bridge_buffer = Arc::clone(&log_buffer);
        rt.block_on(async move {
            let state_path = PathBuf::from("imgcore-state.json");
            let mut handle = imgcore_tui::AppStateHandle::new(state_path.clone());
            // 用 init_logging 的日志环替换默认空环：batch_status 阶段推导、
            // batch_progress.logs 增量与日志桥共用同一 buffer。
            handle.log_buffer = Arc::clone(&bridge_buffer);
            // 持久化恢复：启动时接线 AppStateHandle::load()（审计 F16/F23/F32 —
            // 持久化只写不读，重启后图库/预设/设置/批历史全部丢失）。
            // 首次运行（无状态文件）记录 info 继续；文件损坏/版本不匹配记录 error
            // 但不阻断启动（修复前不覆盖磁盘）。
            match handle.load().await {
                Ok(()) => tracing::info!(
                    "Restored persisted state from {}",
                    state_path.display()
                ),
                Err(imgcore_state::StateError::Io(e))
                    if e.kind() == std::io::ErrorKind::NotFound =>
                {
                    tracing::info!(
                        "No existing state file at {} — starting fresh",
                        state_path.display()
                    );
                }
                Err(e) => {
                    tracing::error!(
                        "Failed to load state from {}: {} — starting fresh",
                        state_path.display(),
                        e
                    );
                }
            }
            let handle = Arc::new(handle);
            let wrapper = imgcore_tui::AppStateWrapper(handle.clone());
            handle.start_auto_save();

            tauri::Builder::default()
                .plugin(tauri_plugin_dialog::init())
                .manage(wrapper)
                .setup(move |app| {
                    // 日志桥：日志环 -> `app_event`（log_entry）前端推送。
                    imgcore_tui::log_buffer::spawn_log_bridge(
                        app.handle().clone(),
                        Arc::clone(&bridge_buffer),
                    );

                    // 批处理进度 -> `app_event`（batch_progress）：用
                    // AppEvent::BatchProgress 枚举构造（不再手写 json!），
                    // state/stages/elapsed_sec/eta_sec 全部来自调度器进度
                    // 消息（F10：修复前载荷硬编码 stub 且无终态事件——调度器
                    // 在批完成/取消/暂停时发送终态消息，见
                    // imgcore_tasks::batch::run / pause / resume）。
                    // + logs 增量（spec §16）：与日志桥相同的 drain_since
                    // 模式，进度事件间新落环的日志随事件送达。
                    let wrapper = app.state::<imgcore_tui::AppStateWrapper>();
                    let mut rx = wrapper.0.batch_scheduler.progress.subscribe();
                    let app_handle = app.handle().clone();
                    let log_buffer = Arc::clone(&wrapper.0.log_buffer);
                    tokio::spawn(async move {
                        use tauri::Emitter;
                        let mut last_seq = log_buffer.last_seq();
                        loop {
                            match rx.recv().await {
                                Ok(p) => {
                                    let logs: Vec<_> = log_buffer
                                        .drain_since(last_seq)
                                        .into_iter()
                                        .map(|(s, e)| {
                                            last_seq = s;
                                            e
                                        })
                                        .collect();
                                    // 终态：阶段全 done；运行态按本批次日志
                                    // 证据推导（与 batch_status 同源）。
                                    let terminal = matches!(
                                        p.state,
                                        imgcore_tasks::BatchProgressState::Completed
                                            | imgcore_tasks::BatchProgressState::Cancelled
                                    );
                                    let stages = imgcore_tui::commands::batch::derive_stages(
                                        &log_buffer,
                                        p.batch_id,
                                        terminal,
                                    );
                                    let _ = app_handle.emit(
                                        "app_event",
                                        imgcore_tui::AppEvent::BatchProgress {
                                            batch_id: p.batch_id,
                                            state: p.state.as_str().to_string(),
                                            done: p.done as u32,
                                            total: p.total as u32,
                                            success: p.success as u32,
                                            failed: p.failed as u32,
                                            current_file: p.current_file.map(|u| u.to_string()),
                                            stages,
                                            elapsed_sec: p.elapsed_ms / 1000,
                                            // 线性外推只在运行中有效；终态为 null
                                            eta_sec: if terminal {
                                                None
                                            } else {
                                                p.eta_ms.map(|ms| ms / 1000)
                                            },
                                            item_statuses: p.item_statuses,
                                            logs,
                                        },
                                    );
                                }
                                // Lagged：接收器落后被广播通道重置（F10——修复前
                                // while let Ok 使 Lagged 永久退出进度桥）。记录
                                // 警告并继续，后续消息仍可达。
                                Err(tokio::sync::broadcast::error::RecvError::Lagged(
                                    skipped,
                                )) => {
                                    tracing::warn!(
                                        skipped = skipped,
                                        "batch_progress 订阅落后，跳过遗漏消息"
                                    );
                                }
                                Err(tokio::sync::broadcast::error::RecvError::Closed) => {
                                    tracing::error!("batch_progress 通道已关闭，进度桥退出");
                                    break;
                                }
                            }
                        }
                    });

                    // state 保存完成通知 -> `app_event`（state_changed）：
                    // 保存成功即通知前端刷新（useAppStore.onStateChanged →
                    // loadFiles）。实装审计 F08 零发射点变体（state save 后
                    // StateChanged）。
                    {
                        use tauri::Emitter;
                        let mut saved_rx = wrapper.0.state_saved_tx.subscribe();
                        let app_handle = app.handle().clone();
                        tokio::spawn(async move {
                            while saved_rx.recv().await.is_ok() {
                                let _ = app_handle.emit(
                                    "app_event",
                                    imgcore_tui::AppEvent::StateChanged {
                                        state_kind: "library".into(),
                                    },
                                );
                            }
                        });
                    }

                    // 批处理日志回调（code, fields_json）-> 日志环
                    // （level/code/ids/duration 从 fields 提取，message = code）。
                    let ring = Arc::clone(&wrapper.0.log_buffer);
                    wrapper.0.batch_scheduler.set_on_log(move |code, fields| {
                        ring.push(imgcore_tui::log_buffer::log_entry_from_batch_log(
                            code, fields,
                        ));
                    });
                    Ok(())
                })
                .invoke_handler(tauri::generate_handler![
                    // files. (10)
                    imgcore_tui::commands::files::files_list,
                    imgcore_tui::commands::files::files_add,
                    imgcore_tui::commands::files::files_remove,
                    imgcore_tui::commands::files::files_read,
                    imgcore_tui::commands::files::files_thumbnails,
                    imgcore_tui::commands::files::files_metadata,
                    imgcore_tui::commands::files::files_histogram,
                    imgcore_tui::commands::files::files_set_rating,
                    imgcore_tui::commands::files::files_set_tags,
                    imgcore_tui::commands::files::files_open_dialog,
                    imgcore_tui::commands::files::files_select,
                    // operators. (3)
                    imgcore_tui::commands::operators::operators_list,
                    imgcore_tui::commands::operators::operators_categories,
                    imgcore_tui::commands::operators::operators_schema,
                    // pipeline. (18)
                    imgcore_tui::commands::pipeline::pipeline_get_graph,
                    imgcore_tui::commands::pipeline::pipeline_set_graph,
                    imgcore_tui::commands::pipeline::pipeline_save,
                    imgcore_tui::commands::pipeline::pipeline_load,
                    imgcore_tui::commands::pipeline::pipeline_add_node,
                    imgcore_tui::commands::pipeline::pipeline_remove_node,
                    imgcore_tui::commands::pipeline::pipeline_rename_node,
                    imgcore_tui::commands::pipeline::pipeline_toggle_node,
                    imgcore_tui::commands::pipeline::pipeline_connect_nodes,
                    imgcore_tui::commands::pipeline::pipeline_disconnect_nodes,
                    imgcore_tui::commands::pipeline::pipeline_set_params,
                    imgcore_tui::commands::pipeline::pipeline_get_params,
                    imgcore_tui::commands::pipeline::pipeline_copy_node,
                    imgcore_tui::commands::pipeline::pipeline_duplicate_node,
                    imgcore_tui::commands::pipeline::pipeline_execute,
                    imgcore_tui::commands::pipeline::pipeline_validate,
                    imgcore_tui::commands::pipeline::pipeline_status,
                    imgcore_tui::commands::pipeline::pipeline_logs,
                    // groups. (7)
                    imgcore_tui::commands::groups::groups_list,
                    imgcore_tui::commands::groups::groups_create,
                    imgcore_tui::commands::groups::groups_remove,
                    imgcore_tui::commands::groups::groups_rename,
                    imgcore_tui::commands::groups::groups_add_files,
                    imgcore_tui::commands::groups::groups_remove_files,
                    imgcore_tui::commands::groups::groups_set_color,
                    // presets. (3)
                    imgcore_tui::commands::presets::presets_list,
                    imgcore_tui::commands::presets::presets_get,
                    imgcore_tui::commands::presets::presets_save,
                    // batch. (7)
                    imgcore_tui::commands::batch::batch_start,
                    imgcore_tui::commands::batch::batch_cancel,
                    imgcore_tui::commands::batch::batch_pause,
                    imgcore_tui::commands::batch::batch_resume,
                    imgcore_tui::commands::batch::batch_status,
                    imgcore_tui::commands::batch::batch_retry,
                    imgcore_tui::commands::batch::batch_params,
                    // preview. (3)
                    imgcore_tui::commands::preview::preview_request,
                    imgcore_tui::commands::preview::preview_status,
                    imgcore_tui::commands::preview::preview_cancel,
                    // settings. (2)
                    imgcore_tui::commands::settings::settings_get,
                    imgcore_tui::commands::settings::settings_set,
                    // system. (4)
                    imgcore_tui::commands::system::system_ping,
                    imgcore_tui::commands::system::system_info,
                    imgcore_tui::commands::system::system_diagnostics,
                    imgcore_tui::commands::system::system_geocode,
                ])
                .run(tauri::generate_context!())
                .expect("error while running imgcore");
        });
    }

    #[cfg(not(feature = "tauri-backend"))]
    {
        eprintln!(
            "imgcore-tui requires the 'tauri-backend' feature to run as a binary.\n\
             Build with: cargo run -p imgcore-tui --features tauri-backend"
        );
        std::process::exit(1);
    }
}
