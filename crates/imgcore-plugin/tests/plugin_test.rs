//! Unit tests for plugin manifest parsing and ABI checks.

use imgcore_plugin::descriptor::{PluginNodeDescriptor, PluginOpOutput};
use imgcore_plugin::manifest::PluginManifest;

#[test]
fn test_manifest_parsing() {
    let json = br#"{
        "name": "test_plugin",
        "version": "1.0.0",
        "author": "test",
        "description": "a test plugin",
        "abi_min": 1,
        "abi_max": 1
    }"#;
    let m = PluginManifest::from_json(json).unwrap();
    assert_eq!(m.name, "test_plugin");
    assert_eq!(m.version, "1.0.0");
    assert_eq!(m.author, "test");
    assert_eq!(m.description, "a test plugin");
    assert_eq!(m.abi_min, 1);
    assert_eq!(m.abi_max, 1);
    assert_eq!(m.entry_point, "imgcore_register_nodes");
    assert!(m.provides.is_empty());
}

#[test]
fn test_manifest_abi_check() {
    let json = br#"{
        "name": "p",
        "version": "0.1.0",
        "abi_min": 1,
        "abi_max": 2
    }"#;
    let m = PluginManifest::from_json(json).unwrap();
    assert!(m.supports_abi(1));
    assert!(m.supports_abi(2));
    assert!(!m.supports_abi(0));
    assert!(!m.supports_abi(3));
}

#[test]
fn test_manifest_missing_field() {
    let json = br#"{"name": "bad"}"#;
    assert!(PluginManifest::from_json(json).is_err());
}

#[test]
fn test_manifest_invalid_json() {
    let json = b"not valid json";
    assert!(PluginManifest::from_json(json).is_err());
}

#[test]
fn test_load_nonexistent_plugin() {
    use imgcore_plugin::loader::LoadedPlugin;
    use std::path::Path;

    let result = LoadedPlugin::load(Path::new("/nonexistent/plugin_dir"));
    assert!(result.is_err());
}

#[test]
fn test_plugin_op_output_is_send() {
    fn assert_send<T: Send>() {}
    fn assert_sync<T: Sync>() {}
    assert_send::<PluginOpOutput>();
    assert_sync::<PluginOpOutput>();
}

#[test]
fn test_plugin_node_descriptor_is_send() {
    fn assert_send<T: Send>() {}
    fn assert_sync<T: Sync>() {}
    assert_send::<PluginNodeDescriptor>();
    assert_sync::<PluginNodeDescriptor>();
}
