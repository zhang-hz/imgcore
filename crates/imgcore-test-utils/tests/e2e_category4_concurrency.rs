//! E2E tests for Category 4: Concurrency.
//!
//! Verifies that shared images, CoW semantics, cancellation tokens, the DAG
//! scheduler, plugin FFI descriptors, and `AlignedVec` are all safe to use
//! across threads. Implemented per spec §8.10.

use imgcore_buffer::{AlignedVec, ColorSpaceTag, ImageF32, SharedImage};
use imgcore_plugin::descriptor::PluginOpOutput;
use std::sync::Arc;
use std::thread;

#[test]
fn e2e_c4_shared_image_multi_reader() {
    let img = Arc::new(ImageF32::new(64, 64, 4, ColorSpaceTag::LinearRgb).unwrap());
    let s1 = Arc::clone(&img);
    let s2 = Arc::clone(&img);
    let s3 = Arc::clone(&img);

    let h1 = thread::spawn(move || s1.as_slice().len());
    let h2 = thread::spawn(move || s2.as_slice().len());
    let h3 = thread::spawn(move || s3.as_slice().len());

    let l1 = h1.join().unwrap();
    let l2 = h2.join().unwrap();
    let l3 = h3.join().unwrap();

    assert_eq!(l1, 64 * 64 * 4);
    assert_eq!(l2, 64 * 64 * 4);
    assert_eq!(l3, 64 * 64 * 4);
}

#[test]
fn e2e_c4_cow_clone_for_write_single_owner_zero_copy() {
    let img: SharedImage =
        Arc::new(ImageF32::new(10, 10, 4, ColorSpaceTag::LinearRgb).unwrap());
    assert_eq!(Arc::strong_count(&img), 1);
    let cloned = imgcore_buffer::cow_clone_for_write(&img).unwrap();
    // Single-owner: cow_clone_for_write hands back the same Arc.
    assert_eq!(Arc::strong_count(&img), 2);
    assert_eq!(cloned.image_id(), img.image_id());
}

#[test]
fn e2e_c4_cow_clone_for_write_multi_owner_clones() {
    let img: SharedImage =
        Arc::new(ImageF32::new(10, 10, 4, ColorSpaceTag::LinearRgb).unwrap());
    // Hold an extra reference so strong_count > 1.
    let _s2 = Arc::clone(&img);
    let cloned = imgcore_buffer::cow_clone_for_write(&img).unwrap();
    // Multi-owner: a deep copy was made, with a fresh image_id.
    assert_ne!(cloned.image_id(), img.image_id());
    // cloned is the sole owner of its buffer (no further arcs alive for it).
    assert_eq!(Arc::strong_count(&cloned), 1);
}

#[test]
fn e2e_c4_cancel_token_thread_safe() {
    use imgcore_dag::CancelToken;
    let token = Arc::new(CancelToken::new());
    let t2 = Arc::clone(&token);
    let h = thread::spawn(move || {
        let mut count = 0;
        for _ in 0..100 {
            if t2.is_cancelled() {
                count += 1;
            }
        }
        count
    });
    for _ in 0..100 {
        let _ = token.is_cancelled();
    }
    token.cancel();
    let _seen = h.join().unwrap();
    assert!(token.is_cancelled());
}

#[test]
fn e2e_c4_scheduler_thread_safe_evaluate() {
    use imgcore_dag::{Graph, Scheduler};
    use imgcore_ops_sdk::MemoryInput;
    let img = Arc::new(ImageF32::new(8, 8, 4, ColorSpaceTag::LinearRgb).unwrap());
    let mut g = Graph::new();
    g.add_node(Box::new(MemoryInput::new("in", img)));
    let g = Arc::new(std::sync::Mutex::new(g));
    let sched = Arc::new(Scheduler::new(Arc::clone(&g)));

    let s1 = Arc::clone(&sched);
    let s2 = Arc::clone(&sched);

    let h1 = thread::spawn(move || s1.evaluate());
    let h2 = thread::spawn(move || s2.evaluate());

    h1.join().unwrap().expect("evaluate #1");
    h2.join().unwrap().expect("evaluate #2");
}

#[test]
fn e2e_c4_plugin_op_output_send() {
    fn assert_send<T: Send>() {}
    fn assert_sync<T: Sync>() {}
    assert_send::<PluginOpOutput>();
    assert_sync::<PluginOpOutput>();
}

#[test]
fn e2e_c4_image_f32_send_sync() {
    fn assert_send<T: Send>() {}
    fn assert_sync<T: Sync>() {}
    assert_send::<ImageF32>();
    assert_sync::<ImageF32>();
    assert_send::<SharedImage>();
    assert_sync::<SharedImage>();
}

#[test]
fn e2e_c4_aligned_vec_thread_safe() {
    let v = std::sync::Arc::new(std::sync::Mutex::new(
        AlignedVec::<f32>::with_capacity_zeroed(1024, 64).unwrap(),
    ));
    let v2 = Arc::clone(&v);
    let h = thread::spawn(move || v2.lock().unwrap().len());
    assert_eq!(v.lock().unwrap().len(), 1024);
    assert_eq!(h.join().unwrap(), 1024);
}
