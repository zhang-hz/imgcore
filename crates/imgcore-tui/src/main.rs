// imgcore-tui — Tauri 2 binary entrypoint.
// Requires the `tauri-backend` feature; without it prints a helpful error.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::path::PathBuf;
use std::sync::Arc;

fn main() {
    #[cfg(feature = "tauri-backend")]
    {
        imgcore_tui::logging::init_logging("dev").expect("init logging");

        let rt = imgcore_tui::runtime::runtime();
        rt.block_on(async {
            let state_path = PathBuf::from("imgcore-state.json");
            let handle = Arc::new(imgcore_tui::AppStateHandle::new(state_path));
            let wrapper = imgcore_tui::AppStateWrapper(handle);

            tauri::Builder::default()
                .manage(wrapper)
                .invoke_handler(tauri::generate_handler![
                    // Old commands
                    imgcore_tui::commands::list_files,
                    imgcore_tui::commands::add_files,
                    imgcore_tui::commands::remove_files,
                    imgcore_tui::commands::read_file,
                    imgcore_tui::commands::read_thumbnails,
                    imgcore_tui::commands::create_group,
                    imgcore_tui::commands::list_groups,
                    imgcore_tui::commands::get_preset,
                    imgcore_tui::commands::save_preset,
                    imgcore_tui::commands::list_presets,
                    imgcore_tui::commands::run_batch,
                    imgcore_tui::commands::run_batch_cancel,
                    imgcore_tui::commands::set_dag_param,
                    imgcore_tui::commands::get_settings,
                    imgcore_tui::commands::set_settings,
                    imgcore_tui::commands::delete_group,
                    imgcore_tui::commands::add_to_group,
                    imgcore_tui::commands::get_batch_state,
                    imgcore_tui::commands::get_dag_state,
                    imgcore_tui::commands::get_error_log,
                    imgcore_tui::commands::geocode_query,
                    imgcore_tui::commands::geocode_search,
                    // New v2 commands
                    imgcore_tui::commands::system::system_ping,
                    imgcore_tui::commands::system::system_info,
                    imgcore_tui::commands::system::system_diagnostics,
                    imgcore_tui::commands::system::system_geocode,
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
                    // v2 operators
                    imgcore_tui::commands::operators::operators_list,
                    imgcore_tui::commands::operators::operators_categories,
                    imgcore_tui::commands::operators::operators_schema,
                    // v2 presets
                    imgcore_tui::commands::presets::presets_list,
                    imgcore_tui::commands::presets::presets_get,
                    imgcore_tui::commands::presets::presets_save,
                    // v2 batch
                    imgcore_tui::commands::batch::batch_start,
                    imgcore_tui::commands::batch::batch_cancel,
                    imgcore_tui::commands::batch::batch_pause,
                    imgcore_tui::commands::batch::batch_resume,
                    imgcore_tui::commands::batch::batch_status,
                    imgcore_tui::commands::batch::batch_retry,
                    imgcore_tui::commands::batch::batch_params,
                    // v2 pipeline
                    imgcore_tui::commands::pipeline::pipeline_save,
                    imgcore_tui::commands::pipeline::pipeline_load,
                    imgcore_tui::commands::pipeline::pipeline_add_node,
                    imgcore_tui::commands::pipeline::pipeline_remove_node,
                    imgcore_tui::commands::pipeline::pipeline_rename_node,
                    imgcore_tui::commands::pipeline::pipeline_toggle_node,
                    imgcore_tui::commands::pipeline::pipeline_connect_nodes,
                    imgcore_tui::commands::pipeline::pipeline_disconnect_nodes,
                    // v2 pipeline params + exec + status
                    imgcore_tui::commands::pipeline::pipeline_set_params,
                    imgcore_tui::commands::pipeline::pipeline_get_params,
                    imgcore_tui::commands::pipeline::pipeline_copy_node,
                    imgcore_tui::commands::pipeline::pipeline_duplicate_node,
                    imgcore_tui::commands::pipeline::pipeline_execute,
                    imgcore_tui::commands::pipeline::pipeline_validate,
                    imgcore_tui::commands::pipeline::pipeline_status,
                    imgcore_tui::commands::pipeline::pipeline_logs,
                    // v2 preview
                    imgcore_tui::commands::preview::preview_request,
                    imgcore_tui::commands::preview::preview_status,
                    imgcore_tui::commands::preview::preview_cancel,
                    // v2 groups
                    imgcore_tui::commands::groups::groups_list,
                    imgcore_tui::commands::groups::groups_create,
                    imgcore_tui::commands::groups::groups_remove,
                    imgcore_tui::commands::groups::groups_rename,
                    imgcore_tui::commands::groups::groups_add_files,
                    imgcore_tui::commands::groups::groups_remove_files,
                    imgcore_tui::commands::groups::groups_set_color,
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
