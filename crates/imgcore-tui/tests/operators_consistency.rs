// crates/imgcore-tui/tests/operators_consistency.rs
//! T0 验收：operators_list 与 OpRegistry 完全一致（唯一真相源）
#![cfg(feature = "tauri-backend")]
use imgcore_ops_builtin::registry::register_all;
use imgcore_ops_sdk::OpRegistry;
use imgcore_tui::commands::operators::operators_data::{all_operators, OpDescriptor as TuiOp};

fn build_registry() -> OpRegistry {
    let mut r = OpRegistry::new();
    register_all(&mut r);
    r
}

#[test]
fn list_matches_registry_exactly() {
    let registry = build_registry();
    let listed = all_operators(&registry); // 注意：签名带 registry 参数（实现约定）
    let registry_ids: Vec<String> = registry.list().into_iter().map(|d| d.id).collect();
    let listed_ids: Vec<String> = listed.iter().map(|d| d.id.clone()).collect();
    assert_eq!(listed_ids, registry_ids, "前端列表必须与 OpRegistry 完全一致");
}

#[test]
fn all_ids_have_image_prefix() {
    let registry = build_registry();
    let listed = all_operators(&registry);
    assert_eq!(listed.len(), 10);
    for op in &listed {
        assert!(op.id.starts_with("image."), "id {} 必须以 image. 开头", op.id);
    }
}

#[test]
fn every_op_has_schema() {
    // schema 转换器对每个算子都能产出前端 OperatorSchema
    let registry = build_registry();
    for desc in registry.list() {
        let schema = imgcore_tui::commands::operators::mod_utils::schema_to_operator_schema(
            &desc.id, &desc.display_name, &desc.category, &desc.schema_json,
        );
        assert!(!schema.parameters.is_empty() || desc.category == imgcore_ops_sdk::OpCategory::Input,
            "{} 必须有参数（input 除外）", desc.id);
        // 端口默认规则（T0 决议）：Input 只有输出端口、Output 只有输入端口
        assert!(!schema.inputs.is_empty() || desc.category == imgcore_ops_sdk::OpCategory::Input,
            "{} 必须有输入端口（input 除外）", desc.id);
        assert!(!schema.outputs.is_empty() || desc.category == imgcore_ops_sdk::OpCategory::Output,
            "{} 必须有输出端口（output 除外）", desc.id);
    }
}

#[test]
fn no_fake_builtin_operators() {
    let registry = build_registry();
    let listed = all_operators(&registry);
    let fake_ids = ["builtin:lut3d", "builtin:ai_denoise", "builtin:lens_correct",
                    "builtin:exif_rw", "builtin:gps_set", "builtin:time_shift",
                    "builtin:heif_encoder", "builtin:jxl_encoder", "builtin:avif_encoder",
                    "builtin:tiff_encoder", "builtin:png_encoder", "builtin:transform"];
    for id in fake_ids {
        assert!(!listed.iter().any(|o| o.id == id), "虚构算子 {} 必须移除", id);
    }
}
