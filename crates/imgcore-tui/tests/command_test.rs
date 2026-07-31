// Integration tests for Tauri commands in imgcore-tui.
//
// These are compile-time and structural tests since Tauri commands
// require the full Tauri runtime to execute. Full integration testing
// is done at the application level.

#![cfg(feature = "tauri-backend")]

use imgcore_tui::commands::files::{files_add, files_list, files_remove};
use imgcore_tui::commands::groups::{groups_create, groups_list};
use imgcore_tui::commands::operators::{operators_categories, operators_list, operators_schema};
use imgcore_tui::commands::presets::presets_list;
use imgcore_tui::commands::settings::settings_get;

/// Verify that command function items exist with correct names.
#[test]
fn test_command_signatures_compile() {
    let _ = files_list;
    let _ = files_add;
    let _ = files_remove;
    let _ = groups_create;
    let _ = groups_list;
    let _ = presets_list;
    let _ = settings_get;
    let _ = operators_list;
    let _ = operators_categories;
    let _ = operators_schema;
}
