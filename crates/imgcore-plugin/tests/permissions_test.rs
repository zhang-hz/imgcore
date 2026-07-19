//! Integration tests for the plugin permission model.
//!
//! Covers:
//! * Standalone [`PermissionSet`] / [`check`] semantics.
//! * Manifest round-trip with declared permissions (including strict rejection
//!   of unknown strings).
//! * `HostApiV1` permission propagation.
//! * `LoadedPlugin::permissions` mirror the manifest declaration.
//! * JSON serde compatibility for `PermissionSet`.

use imgcore_plugin::descriptor::HostApiV1;
use imgcore_plugin::host_api::{make_host_api, static_host_api};
use imgcore_plugin::manifest::PluginManifest;
use imgcore_plugin::permissions::{
    check, parse_permission, Permission, PermissionError, PermissionSet,
};

#[test]
fn empty_permissions_deny_all() {
    let perms = PermissionSet::new();
    assert!(check(&perms, Permission::FsRead).is_err());
    assert!(check(&perms, Permission::Network).is_err());
    assert!(check(&perms, Permission::Exec).is_err());
    assert!(check(&perms, Permission::Gpu).is_err());
}

#[test]
fn grant_specific_permission() {
    let mut perms = PermissionSet::new();
    perms.grant(Permission::FsRead);
    assert!(check(&perms, Permission::FsRead).is_ok());
    assert!(check(&perms, Permission::FsWrite).is_err());
}

#[test]
fn manifest_with_permissions_parses_and_populates() {
    let json = br#"{
        "name": "x",
        "version": "1.0",
        "abi_min": 1,
        "abi_max": 1,
        "provides": [],
        "permissions": ["fs_read", "network"]
    }"#;
    let m = PluginManifest::from_json(json).unwrap();
    assert_eq!(m.permissions.len(), 2);
    assert!(m.permissions.contains(&Permission::FsRead));
    assert!(m.permissions.contains(&Permission::Network));
    assert!(!m.permissions.contains(&Permission::Exec));
}

#[test]
fn manifest_without_permissions_defaults_to_empty() {
    let json = br#"{"name":"x","version":"1.0","abi_min":1,"abi_max":1,"provides":[]}"#;
    let m = PluginManifest::from_json(json).unwrap();
    assert!(m.permissions.is_empty());
}

#[test]
fn permission_set_serialization_round_trip() {
    let perms = PermissionSet::from_vec(vec![Permission::FsRead, Permission::Network]);
    let json = serde_json::to_string(&perms).unwrap();
    let restored: PermissionSet = serde_json::from_str(&json).unwrap();
    assert!(restored.contains(Permission::FsRead));
    assert!(restored.contains(Permission::Network));
    assert!(!restored.contains(Permission::Exec));
}

#[test]
fn manifest_rejects_unknown_permission_string() {
    // Strict mode: a typo like "fsread" must fail at parse time.
    let json = br#"{"name":"x","version":"1.0","abi_min":1,"abi_max":1,"provides":[],"permissions":["fsread"]}"#;
    let r = PluginManifest::from_json(json);
    assert!(
        r.is_err(),
        "manifest with unknown permission string should fail to parse"
    );
}

#[test]
fn parse_permission_recognises_all_variants() {
    assert_eq!(parse_permission("fs_read").unwrap(), Permission::FsRead);
    assert_eq!(parse_permission("fs_write").unwrap(), Permission::FsWrite);
    assert_eq!(parse_permission("network").unwrap(), Permission::Network);
    assert_eq!(parse_permission("exec").unwrap(), Permission::Exec);
    assert_eq!(parse_permission("env_read").unwrap(), Permission::EnvRead);
    assert_eq!(parse_permission("ui_panel").unwrap(), Permission::UiPanel);
    assert_eq!(
        parse_permission("large_alloc").unwrap(),
        Permission::LargeAlloc
    );
    assert_eq!(parse_permission("gpu").unwrap(), Permission::Gpu);
}

#[test]
fn parse_permission_rejects_unknown() {
    assert!(matches!(
        parse_permission("FS_READ"), // wrong case
        Err(PermissionError::Unknown(_))
    ));
    assert!(matches!(
        parse_permission("file_read"), // wrong word
        Err(PermissionError::Unknown(_))
    ));
    assert!(parse_permission("").is_err());
}

#[test]
fn permission_as_str_is_stable() {
    // These strings appear in manifest.json on disk — they MUST NOT change
    // without a migration plan.
    assert_eq!(Permission::FsRead.as_str(), "fs_read");
    assert_eq!(Permission::FsWrite.as_str(), "fs_write");
    assert_eq!(Permission::Network.as_str(), "network");
    assert_eq!(Permission::Exec.as_str(), "exec");
    assert_eq!(Permission::EnvRead.as_str(), "env_read");
    assert_eq!(Permission::UiPanel.as_str(), "ui_panel");
    assert_eq!(Permission::LargeAlloc.as_str(), "large_alloc");
    assert_eq!(Permission::Gpu.as_str(), "gpu");
}

#[test]
fn static_host_api_has_no_permissions() {
    let api = static_host_api();
    assert!(check(&api.permissions, Permission::FsRead).is_err());
    assert!(check(&api.permissions, Permission::Network).is_err());
}

#[test]
fn make_host_api_carries_declared_permissions() {
    let mut granted = PermissionSet::new();
    granted.grant(Permission::FsRead);
    granted.grant(Permission::Gpu);
    let api = make_host_api(granted);
    assert!(check(&api.permissions, Permission::FsRead).is_ok());
    assert!(check(&api.permissions, Permission::Gpu).is_ok());
    assert!(check(&api.permissions, Permission::Network).is_err());
}

#[test]
fn host_api_v1_layout_is_consistent_across_construction() {
    // Both the static and a custom-built HostApiV1 should agree on abi_version.
    let static_api = static_host_api();
    let custom = make_host_api(PermissionSet::new());
    assert_eq!(static_api.abi_version, custom.abi_version);
    assert_eq!(static_api.abi_version, imgcore_plugin::abi::ABI_VERSION);
}

#[test]
fn permission_set_iter_covers_all() {
    let perms = PermissionSet::from_vec(vec![
        Permission::FsRead,
        Permission::Network,
        Permission::Exec,
    ]);
    let collected: std::collections::HashSet<_> = perms.iter().copied().collect();
    assert_eq!(collected.len(), 3);
    assert!(collected.contains(&Permission::FsRead));
    assert!(collected.contains(&Permission::Network));
    assert!(collected.contains(&Permission::Exec));
}

#[test]
fn permission_set_revoke_removes() {
    let mut perms = PermissionSet::new();
    perms.grant(Permission::FsRead);
    assert!(perms.contains(Permission::FsRead));
    perms.revoke(Permission::FsRead);
    assert!(!perms.contains(Permission::FsRead));
    // Revoking twice is a no-op, not an error.
    perms.revoke(Permission::FsRead);
    assert!(!perms.contains(Permission::FsRead));
}

#[test]
fn from_vec_dedupes_repeated_permissions() {
    let perms = PermissionSet::from_vec(vec![
        Permission::FsRead,
        Permission::FsRead,
        Permission::Network,
    ]);
    assert_eq!(perms.len(), 2);
    assert!(!perms.is_empty());
}

#[test]
fn empty_set_is_empty() {
    let perms = PermissionSet::new();
    assert!(perms.is_empty());
    assert_eq!(perms.len(), 0);
    assert_eq!(perms.iter().count(), 0);
}

#[test]
fn host_api_v1_is_send_and_sync() {
    fn assert_send<T: Send>() {}
    fn assert_sync<T: Sync>() {}
    assert_send::<HostApiV1>();
    assert_sync::<HostApiV1>();
}

#[test]
fn permission_error_display_matches_string_form() {
    // Verify error messages are user-friendly — used in tracing output.
    let err = PermissionError::Denied(Permission::FsRead);
    let msg = err.to_string();
    assert!(msg.contains("fs_read"));
    assert!(msg.contains("denied"));
}

#[test]
fn permission_error_unknown_display() {
    let err = PermissionError::Unknown("fsread".to_string());
    let msg = err.to_string();
    assert!(msg.contains("fsread"));
    assert!(msg.contains("unknown"));
}
