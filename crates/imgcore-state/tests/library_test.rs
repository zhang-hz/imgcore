use imgcore_state::{FileEntry, FileGroup, FileLibrary};
use std::path::PathBuf;

#[test]
fn test_add_remove_file() {
    let mut lib = FileLibrary::new();
    let entry = FileEntry {
        id: uuid::Uuid::new_v4(),
        path: PathBuf::from("/tmp/test.jpg"),
        size: 1024,
        mtime: 0,
        rating: None,
        color_label: None,
        tags: Vec::new(),
    };
    let id = entry.id;
    lib.add_file(entry);
    assert_eq!(lib.files().len(), 1);
    lib.remove_file(id);
    assert_eq!(lib.files().len(), 0);
}

#[test]
fn test_create_group_with_files() {
    let mut lib = FileLibrary::new();
    let id1 = lib.add_path("/tmp/a.jpg");
    let id2 = lib.add_path("/tmp/b.jpg");
    let gid = lib.create_group("Vacation", &[id1, id2], None).unwrap();
    assert_eq!(lib.group(gid).unwrap().file_ids().len(), 2);
}

#[test]
fn test_group_contains_file() {
    let mut lib = FileLibrary::new();
    let id = lib.add_path("/tmp/c.jpg");
    let gid = lib.create_group("Test", &[id], None).unwrap();
    assert!(lib.group(gid).unwrap().file_ids().contains(&id));
}

#[test]
fn test_backward_compat_file_entry() {
    // Old format JSON without rating/tags
    let json = r#"{"id":"00000000-0000-0000-0000-000000000001","path":"/tmp/test.jpg","size":1024,"mtime":0}"#;
    let entry: FileEntry = serde_json::from_str(json).expect("old FileEntry should deserialize");
    assert!(entry.rating.is_none());
    assert!(entry.color_label.is_none());
    assert!(entry.tags.is_empty());
}

#[test]
fn test_backward_compat_file_group() {
    // Old format JSON without color/created_at
    let json = r#"{"id":"00000000-0000-0000-0000-000000000002","name":"Vacation","file_ids":[]}"#;
    let group: FileGroup = serde_json::from_str(json).expect("old FileGroup should deserialize");
    assert!(group.color.is_none());
    assert_eq!(group.created_at, 0);
}
