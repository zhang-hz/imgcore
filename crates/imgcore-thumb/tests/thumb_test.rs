#![allow(unused_imports, unused_variables, dead_code)]
use imgcore_buffer::{ColorSpaceTag, ImageF32, Orientation};
use imgcore_thumb::{ThumbnailCache, ThumbnailSize};
use std::sync::Arc;
use uuid::Uuid;

#[test]
fn test_cache_put_get() {
    let cache = ThumbnailCache::new(10);
    let id = Uuid::new_v4();
    let img = Arc::new(ImageF32::new(64, 64, 4, ColorSpaceTag::Srgb).unwrap());
    cache.put(id, ThumbnailSize::Small, img.clone()).unwrap();
    let got = cache.get(id, ThumbnailSize::Small);
    assert!(got.is_some());
}

#[test]
fn test_cache_invalidate() {
    let cache = ThumbnailCache::new(10);
    let id = Uuid::new_v4();
    let img = Arc::new(ImageF32::new(64, 64, 4, ColorSpaceTag::Srgb).unwrap());
    cache.put(id, ThumbnailSize::Small, img).unwrap();
    cache.invalidate(id);
    assert!(cache.get(id, ThumbnailSize::Small).is_none());
}

#[test]
fn test_cache_miss_returns_none() {
    let cache = ThumbnailCache::new(10);
    let id = Uuid::new_v4();
    assert!(cache.get(id, ThumbnailSize::Medium).is_none());
}

#[test]
fn test_orientation_default() {
    let orient = Orientation::default();
    assert_eq!(orient, Orientation::Identity);
}

#[test]
fn test_orientation_default_via_metabag() {
    let bag = imgcore_meta::MetaDataBag::default();
    assert_eq!(bag.orientation, Orientation::Identity);
}
