#![allow(unused_imports, unused_variables, dead_code)]
use imgcore_state::{FileEntry, FileLibrary};
use std::path::PathBuf;

#[test]
fn test_add_remove_file() {
    let mut lib = FileLibrary::new();
    let entry = FileEntry {
        id: uuid::Uuid::new_v4(),
        path: PathBuf::from("/tmp/test.jpg"),
        size: 1024,
        mtime: 0,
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
    let gid = lib.create_group("Vacation", &[id1, id2]).unwrap();
    assert_eq!(lib.group(gid).unwrap().file_ids().len(), 2);
}

#[test]
fn test_group_contains_file() {
    let mut lib = FileLibrary::new();
    let id = lib.add_path("/tmp/c.jpg");
    let gid = lib.create_group("Test", &[id]).unwrap();
    assert!(lib.group(gid).unwrap().file_ids().contains(&id));
}
