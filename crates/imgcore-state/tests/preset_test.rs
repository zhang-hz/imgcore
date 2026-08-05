//! F09/F11 回归：Preset 反序列化兼容旧持久化格式。
//!
//! 旧版状态文件只存 { id, name, graph }（无 metadata 字段），修复前
//! Preset.metadata 为必填字段，旧文件反序列化直接失败导致启动/加载报错。
//! 修复：metadata 加 #[serde(default)]，缺失时回落 PresetMetadata::default()。

use imgcore_state::preset::PresetMetadata;
use imgcore_state::Preset;
use serde_json::json;
use uuid::Uuid;

fn minimal_graph_json() -> serde_json::Value {
    // PersistedGraph 的 serde 形状（imgcore-dag）：format_version + 节点/边。
    // 空图即可——反序列化不要求有节点。
    json!({ "format_version": 1, "nodes": [], "edges": [] })
}

#[test]
fn old_format_without_metadata_deserializes() {
    let id = Uuid::new_v4();
    let json = serde_json::json!({
        "id": id,
        "name": "旧预置",
        "graph": minimal_graph_json(),
    });
    let preset: Preset = serde_json::from_value(json).expect("旧格式（缺 metadata）必须可反序列化");
    assert_eq!(preset.id, id);
    assert_eq!(preset.name, "旧预置");
    // 缺失的 metadata 回落默认值
    assert_eq!(preset.metadata.created_at, 0);
    assert_eq!(preset.metadata.updated_at, 0);
    assert!(preset.metadata.description.is_empty());
    assert!(preset.metadata.icon_path.is_none());
}

#[test]
fn new_format_with_metadata_deserializes() {
    let id = Uuid::new_v4();
    let json = serde_json::json!({
        "id": id,
        "name": "新预置",
        "graph": minimal_graph_json(),
        "metadata": {
            "created_at": 100,
            "updated_at": 200,
            "description": "描述",
            "icon_path": "/icons/a.png",
        },
    });
    let preset: Preset = serde_json::from_value(json).expect("完整格式必须可反序列化");
    assert_eq!(preset.metadata.created_at, 100);
    assert_eq!(preset.metadata.updated_at, 200);
    assert_eq!(preset.metadata.description, "描述");
    assert_eq!(
        preset.metadata.icon_path.as_deref().map(|p| p.to_str().unwrap()),
        Some("/icons/a.png")
    );
}

#[test]
fn metadata_partial_fields_fallback_to_default() {
    // metadata 存在但部分字段缺失（更早中间版本）→ 逐字段回落默认值
    let json = serde_json::json!({
        "id": Uuid::new_v4(),
        "name": "n",
        "graph": minimal_graph_json(),
        "metadata": { "created_at": 42 },
    });
    let preset: Preset = serde_json::from_value(json).expect("部分字段缺失必须可反序列化");
    assert_eq!(preset.metadata.created_at, 42);
    assert_eq!(preset.metadata.updated_at, 0);
    assert!(preset.metadata.description.is_empty());
    assert!(preset.metadata.icon_path.is_none());
}

#[test]
fn preset_new_uses_current_timestamp() {
    let preset = Preset::new("t", imgcore_dag::persistence::PersistedGraph::default());
    assert_eq!(preset.name, "t");
    assert!(!preset.id.is_nil());
    // created/updated 相同且为当前时间（1e9 秒 ≈ 2001 年，下限防御）
    assert_eq!(preset.metadata.created_at, preset.metadata.updated_at);
    assert!(preset.metadata.created_at > 1_000_000_000);
    assert!(preset.metadata.icon_path.is_none());
}

#[test]
fn preset_metadata_default_is_zero_value() {
    let m = PresetMetadata::default();
    assert_eq!(m.created_at, 0);
    assert_eq!(m.updated_at, 0);
    assert!(m.description.is_empty());
    assert!(m.icon_path.is_none());
}
