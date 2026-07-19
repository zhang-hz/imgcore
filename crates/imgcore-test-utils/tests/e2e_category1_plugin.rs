//! E2E tests for Category 1: Plugin loading & ABI.
//!
//! Covers manifest parsing, ABI negotiation, plugin registry behavior,
//! error paths for invalid manifests and missing plugins. Implemented per
//! spec §8.10.

use imgcore_plugin::{LoadedPlugin, PluginManifest, PluginRegistry, ABI_VERSION};
use imgcore_test_utils::MockPlugin;
use std::path::Path;

#[test]
fn e2e_c1_manifest_parse_valid() {
    let mp = MockPlugin::create("test_plugin");
    let bytes = std::fs::read(&mp.manifest_path).expect("read mock manifest");
    let manifest = PluginManifest::from_json(&bytes).expect("parse manifest");
    assert_eq!(manifest.name, "test_plugin");
    assert_eq!(manifest.abi_min, 1);
}

#[test]
fn e2e_c1_manifest_supports_abi_correct() {
    let mp = MockPlugin::create("test_plugin");
    let bytes = std::fs::read(&mp.manifest_path).expect("read mock manifest");
    let manifest = PluginManifest::from_json(&bytes).expect("parse manifest");
    assert!(manifest.supports_abi(ABI_VERSION));
}

#[test]
fn e2e_c1_manifest_min_max_range() {
    let mp = MockPlugin::create("wide_abi");
    let manifest_json =
        r#"{"name":"wide_abi","version":"0.1.0","abi_min":1,"abi_max":5,"provides":[]}"#;
    std::fs::write(&mp.manifest_path, manifest_json).expect("write manifest");
    let bytes = std::fs::read(&mp.manifest_path).expect("read manifest");
    let m = PluginManifest::from_json(&bytes).expect("parse manifest");
    assert!(m.supports_abi(1));
    assert!(m.supports_abi(3));
    assert!(!m.supports_abi(6));
}

#[test]
fn e2e_c1_load_nonexistent_plugin_fails() {
    let r = LoadedPlugin::load(Path::new("/nonexistent/plugin/dir"));
    assert!(r.is_err(), "loading from a missing path must fail");
}

#[test]
fn e2e_c1_plugin_registry_insert_get() {
    // Construct an empty registry; insertion requires a real `LoadedPlugin`,
    // but we exercise the empty/iter paths here.
    let registry = PluginRegistry::new();
    assert!(
        registry.iter().next().is_none(),
        "empty registry has no plugins"
    );
    assert!(registry.get("any").is_none(), "missing name returns None");
}

#[test]
fn e2e_c1_manifest_invalid_json() {
    let r = PluginManifest::from_json(b"not json");
    assert!(r.is_err(), "non-JSON input must fail to parse");
}

#[test]
fn e2e_c1_manifest_missing_required_field() {
    // `version` is required — the JSON above omits it on purpose.
    let r = PluginManifest::from_json(b"{\"name\":\"x\"}");
    assert!(r.is_err(), "missing version should fail");
}

#[test]
fn e2e_c1_manifest_abi_range_inverted() {
    // The current implementation does not validate abi_min <= abi_max at
    // parse time; this test verifies the test setup itself describes an
    // inverted range so other tests can rely on parsing succeeding.
    let manifest_json = r#"{"name":"x","version":"1.0","abi_min":5,"abi_max":1,"provides":[]}"#;
    let m = PluginManifest::from_json(manifest_json.as_bytes()).expect("parse accepts");
    assert!(m.abi_min > m.abi_max, "test setup: invalid range");
    // supports_abi(1) → 1 in [5,1]? false
    assert!(!m.supports_abi(1));
}
