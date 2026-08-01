// crates/imgcore-tui/tests/operators_consistency.rs
//! T0 验收：operators_list 与 OpRegistry 完全一致（唯一真相源）
#![cfg(feature = "tauri-backend")]
use imgcore_ops_builtin::registry::register_all;
use imgcore_ops_sdk::OpRegistry;
use imgcore_tui::commands::operators::operators_data::all_operators;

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
    assert_eq!(
        listed_ids, registry_ids,
        "前端列表必须与 OpRegistry 完全一致"
    );
}

#[test]
fn all_ids_have_image_prefix() {
    let registry = build_registry();
    let listed = all_operators(&registry);
    assert_eq!(listed.len(), 10);
    for op in &listed {
        assert!(
            op.id.starts_with("image."),
            "id {} 必须以 image. 开头",
            op.id
        );
    }
}

#[test]
fn every_op_has_schema() {
    // schema 转换器对每个算子都能产出前端 OperatorSchema
    let registry = build_registry();
    for desc in registry.list() {
        let schema = imgcore_tui::commands::operators::mod_utils::schema_to_operator_schema(
            &desc.id,
            &desc.display_name,
            &desc.category,
            &desc.schema_json,
        );
        assert!(
            !schema.parameters.is_empty() || desc.category == imgcore_ops_sdk::OpCategory::Input,
            "{} 必须有参数（input 除外）",
            desc.id
        );
        // 端口默认规则（T0 决议）：Input 只有输出端口、Output 只有输入端口
        assert!(
            !schema.inputs.is_empty() || desc.category == imgcore_ops_sdk::OpCategory::Input,
            "{} 必须有输入端口（input 除外）",
            desc.id
        );
        assert!(
            !schema.outputs.is_empty() || desc.category == imgcore_ops_sdk::OpCategory::Output,
            "{} 必须有输出端口（output 除外）",
            desc.id
        );
    }
}

#[test]
fn widgets_match_frontend_contract() {
    // widget 推断必须锁定到前端控件契约（T0 决议 + F2）
    let registry = build_registry();
    let param_of = |op_id: &str, key: &str| {
        let desc = registry.list().into_iter().find(|d| d.id == op_id).unwrap();
        let schema = imgcore_tui::commands::operators::mod_utils::schema_to_operator_schema(
            &desc.id,
            &desc.display_name,
            &desc.category,
            &desc.schema_json,
        );
        schema
            .parameters
            .into_iter()
            .find(|p| p.key == key)
            .unwrap()
    };

    // exposure.ev → Slider（min -10 / max 10 / step 0.01）
    let ev = param_of("image.exposure", "ev");
    assert_eq!(ev.widget, "Slider", "exposure.ev 必须是 Slider");
    assert_eq!(ev.min, Some(-10.0));
    assert_eq!(ev.max, Some(10.0));
    assert_eq!(ev.step, Some(0.01));

    // output.format → Enum
    let format = param_of("image.output", "format");
    assert_eq!(format.widget, "Enum", "output.format 必须是 Enum");
    let evals = format
        .enum_values
        .as_ref()
        .expect("enum 参数必须有 enum_values");
    assert!(evals.iter().any(|v| v == "png"), "enum_values 必须含 png");

    // tone_curve.curve_r → Curve（数组参数）
    let curve_r = param_of("image.tone_curve", "curve_r");
    assert_eq!(curve_r.widget, "Curve", "tone_curve.curve_r 必须是 Curve");

    // crop_rotate_flip.flip_h → Bool
    let flip_h = param_of("image.crop_rotate_flip", "flip_h");
    assert_eq!(flip_h.widget, "Bool", "crop_rotate_flip.flip_h 必须是 Bool");
}

#[test]
fn no_fake_builtin_operators() {
    let registry = build_registry();
    let listed = all_operators(&registry);
    let fake_ids = [
        "builtin:lut3d",
        "builtin:ai_denoise",
        "builtin:lens_correct",
        "builtin:exif_rw",
        "builtin:gps_set",
        "builtin:time_shift",
        "builtin:heif_encoder",
        "builtin:jxl_encoder",
        "builtin:avif_encoder",
        "builtin:tiff_encoder",
        "builtin:png_encoder",
        "builtin:transform",
    ];
    for id in fake_ids {
        assert!(
            !listed.iter().any(|o| o.id == id),
            "虚构算子 {} 必须移除",
            id
        );
    }
}
