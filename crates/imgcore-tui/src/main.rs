// imgcore-tui — Tauri 2 binary entrypoint.
// Requires the `tauri-backend` feature; without it prints a helpful error.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::path::PathBuf;
use std::sync::Arc;

fn main() {
    #[cfg(feature = "tauri-backend")]
    {
        use tracing_subscriber::util::SubscriberInitExt;

        let (subscriber, log_buffer) =
            imgcore_tui::logging::init_logging("dev").expect("init logging");
        subscriber.init();
        tracing::info!("Logging initialized (env: dev)");

        let rt = imgcore_tui::runtime::runtime();
        let bridge_buffer = Arc::clone(&log_buffer);
        rt.block_on(async move {
            let state_path = PathBuf::from("imgcore-state.json");
            let handle = Arc::new(imgcore_tui::AppStateHandle::new(state_path));
            let wrapper = imgcore_tui::AppStateWrapper(handle.clone());
            handle.start_auto_save();

            tauri::Builder::default()
                .manage(wrapper)
                .setup(move |app| {
                    // 日志桥：日志环 -> `app_event`（log_entry）前端推送。
                    imgcore_tui::log_buffer::spawn_log_bridge(
                        app.handle().clone(),
                        Arc::clone(&bridge_buffer),
                    );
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
