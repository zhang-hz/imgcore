#![allow(unused_imports, unused_variables, dead_code)]
use imgcore_buffer::{ColorSpaceTag, ImageF32};
use imgcore_thumb::{ThumbnailCache, ThumbnailSize};
use std::sync::Arc;
use std::thread;
use uuid::Uuid;

#[test]
fn test_concurrent_cache_access() {
    let cache = Arc::new(ThumbnailCache::new(100));

    // Without a real file, we test the LRU concurrent behavior
    let id = Uuid::new_v4();
    let mut handles = vec![];
    for _ in 0..10 {
        let c = Arc::clone(&cache);
        let handle = thread::spawn(move || {
            let img = Arc::new(ImageF32::new(64, 64, 4, ColorSpaceTag::Srgb).unwrap());
            c.put(id, ThumbnailSize::Small, img).unwrap();
        });
        handles.push(handle);
    }
    for h in handles {
        h.join().unwrap();
    }
}
