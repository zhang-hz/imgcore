use imgcore_schema::{builtin_schemas, validate};
use serde_json::json;

// ---------------------------------------------------------------------------
// Exposure schema tests
// ---------------------------------------------------------------------------

#[test]
fn exposure_schema_accepts_valid() {
    let s = builtin_schemas::exposure_schema();
    assert!(validate(&s, &json!({"ev": 0.5})).is_ok());
}

#[test]
fn exposure_schema_rejects_out_of_range() {
    let s = builtin_schemas::exposure_schema();
    assert!(validate(&s, &json!({"ev": 100.0})).is_err());
}

#[test]
fn exposure_schema_rejects_missing_required() {
    let s = builtin_schemas::exposure_schema();
    assert!(validate(&s, &json!({})).is_err());
}

// ---------------------------------------------------------------------------
// Tone Curve schema tests
// ---------------------------------------------------------------------------

#[test]
fn tone_curve_schema_accepts_channel() {
    let s = builtin_schemas::tone_curve_schema();
    assert!(validate(&s, &json!({"curve_r": [0.0, 0.5, 1.0]})).is_ok());
}

#[test]
fn tone_curve_schema_accepts_empty_object() {
    let s = builtin_schemas::tone_curve_schema();
    // No required fields, so empty is valid
    assert!(validate(&s, &json!({})).is_ok());
}

// ---------------------------------------------------------------------------
// Levels schema tests
// ---------------------------------------------------------------------------

#[test]
fn levels_schema_accepts_defaults() {
    let s = builtin_schemas::levels_schema();
    assert!(validate(
        &s,
        &json!({"black_point": 0.0, "white_point": 1.0, "gamma": 1.0})
    )
    .is_ok());
}

#[test]
fn levels_schema_rejects_invalid_gamma() {
    let s = builtin_schemas::levels_schema();
    assert!(validate(&s, &json!({"gamma": 0.0})).is_err());
}

// ---------------------------------------------------------------------------
// White Balance schema tests
// ---------------------------------------------------------------------------

#[test]
fn white_balance_schema_accepts_valid() {
    let s = builtin_schemas::white_balance_schema();
    assert!(validate(&s, &json!({"temperature": 5500.0, "tint": 10.0})).is_ok());
}

#[test]
fn white_balance_schema_rejects_out_of_range_temp() {
    let s = builtin_schemas::white_balance_schema();
    assert!(validate(&s, &json!({"temperature": 500.0})).is_err());
}

// ---------------------------------------------------------------------------
// Contrast / Saturation / Vibrance schema tests
// ---------------------------------------------------------------------------

#[test]
fn contrast_schema_accepts_valid() {
    let s = builtin_schemas::contrast_sat_vibrance_schema();
    assert!(validate(
        &s,
        &json!({"contrast": 0.5, "saturation": 1.2, "vibrance": 0.8})
    )
    .is_ok());
}

#[test]
fn contrast_schema_rejects_invalid() {
    let s = builtin_schemas::contrast_sat_vibrance_schema();
    assert!(validate(&s, &json!({"contrast": 2.0})).is_err());
}

// ---------------------------------------------------------------------------
// Crop / Rotate / Flip schema tests
// ---------------------------------------------------------------------------

#[test]
fn crop_schema_accepts_valid() {
    let s = builtin_schemas::crop_rotate_flip_schema();
    assert!(validate(&s, &json!({"x": 100, "y": 50, "width": 800, "height": 600})).is_ok());
}

#[test]
fn crop_schema_rejects_negative_dimensions() {
    let s = builtin_schemas::crop_rotate_flip_schema();
    assert!(validate(&s, &json!({"width": -1})).is_err());
}

// ---------------------------------------------------------------------------
// Metadata schema tests
// ---------------------------------------------------------------------------

#[test]
fn metadata_schema_accepts_valid() {
    let s = builtin_schemas::metadata_schema();
    assert!(validate(&s, &json!({"tag": "Rating", "value": "5"})).is_ok());
}

// ---------------------------------------------------------------------------
// Color Space schema tests
// ---------------------------------------------------------------------------

#[test]
fn color_space_schema_accepts_valid() {
    let s = builtin_schemas::color_space_schema();
    assert!(validate(&s, &json!({"from": "srgb", "to": "display_p3"})).is_ok());
}

#[test]
fn color_space_schema_rejects_missing_required() {
    let s = builtin_schemas::color_space_schema();
    assert!(validate(&s, &json!({"from": "srgb"})).is_err());
}

#[test]
fn color_space_schema_rejects_invalid_enum() {
    let s = builtin_schemas::color_space_schema();
    assert!(validate(&s, &json!({"from": "srgb", "to": "invalid_space"})).is_err());
}

// ---------------------------------------------------------------------------
// Input / Output schema tests
// ---------------------------------------------------------------------------

#[test]
fn input_schema_accepts_valid() {
    let s = builtin_schemas::input_schema();
    assert!(validate(&s, &json!({"source": "/path/to/image.dng"})).is_ok());
}

#[test]
fn output_schema_accepts_valid() {
    let s = builtin_schemas::output_schema();
    assert!(validate(
        &s,
        &json!({"destination": "/path/to/output.png", "format": "jpeg"})
    )
    .is_ok());
}
