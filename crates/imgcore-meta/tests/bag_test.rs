use imgcore_meta::*;

#[test]
fn new_bag_is_empty() {
    let bag = MetaDataBag::new();
    assert_eq!(bag.user_tags.len(), 0);
    assert_eq!(bag.rating, 0);
}

#[test]
fn rating_validation() {
    let mut bag = MetaDataBag::new();
    bag.rating = 5;
    assert!(bag.validate_rating().is_ok());
    bag.rating = 6;
    assert!(bag.validate_rating().is_err());
    bag.rating = -1;
    assert!(bag.validate_rating().is_ok());
    bag.rating = -2;
    assert!(bag.validate_rating().is_err());
}

#[test]
fn add_tag_works() {
    let mut bag = MetaDataBag::new();
    bag.add_tag("landscape".into());
    bag.add_tag("sunset".into());
    assert_eq!(bag.user_tags.len(), 2);
    bag.add_tag("landscape".into()); // duplicate
    assert_eq!(bag.user_tags.len(), 2);
}

#[test]
fn edit_records_append_only() {
    let mut bag = MetaDataBag::new();
    bag.append_edit(EditRecord::new(
        "exposure",
        serde_json::json!({"ev": 0.0}),
        serde_json::json!({"ev": 1.0}),
    ));
    assert_eq!(bag.edit_history.len(), 1);
}
