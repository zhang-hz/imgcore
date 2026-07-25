use proptest::prelude::*;
use imgcore_schema::widgets::WidgetKind;

proptest! {
    #[test]
    fn widget_kind_roundtrip(kind in prop_oneof![
        Just(WidgetKind::Slider),
        Just(WidgetKind::Number),
        Just(WidgetKind::Enum),
        Just(WidgetKind::Bool),
        Just(WidgetKind::Color),
        Just(WidgetKind::Point),
        Just(WidgetKind::Size),
        Just(WidgetKind::Path),
        Just(WidgetKind::Curve),
        Just(WidgetKind::MaskHls),
        Just(WidgetKind::Lensfun),
        Just(WidgetKind::Rectangle),
        Just(WidgetKind::Brush),
    ]) {
        let json = serde_json::to_string(&kind).unwrap();
        let back: WidgetKind = serde_json::from_str(&json).unwrap();
        assert_eq!(kind, back);
    }
}
