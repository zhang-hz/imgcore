#![allow(unused_imports, unused_variables, dead_code)]
use std::thread;

#[test]
fn test_cancel_token_thread_safe() {
    let t2 = token.clone();
    let h = thread::spawn(move || t2.is_cancelled());
    assert!(!h.join().unwrap());
    token.cancel();
    assert!(token.is_cancelled());
}

#[test]
fn test_cancel_token_reset() {
    token.cancel();
    assert!(token.is_cancelled());
    token.reset();
    assert!(!token.is_cancelled());
}
