// Integration tests for Tauri commands in imgcore-tui.
//
// These are compile-time and structural tests since Tauri commands
// require the full Tauri runtime to execute. Full integration testing
// is done at the application level.

#![cfg(feature = "tauri-backend")]

use imgcore_tui::{
    commands::{
        add_files, create_group, get_settings, list_files, list_groups,
        list_presets, remove_files,
    },
};

/// Verify that command function items exist with correct names.
#[test]
fn test_command_signatures_compile() {
    let _ = list_files;
    let _ = add_files;
    let _ = remove_files;
    let _ = create_group;
    let _ = list_groups;
    let _ = list_presets;
    let _ = get_settings;
}
