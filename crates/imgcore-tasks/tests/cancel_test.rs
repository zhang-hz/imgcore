use imgcore_tasks::CancelToken;
use std::thread;

#[test]
fn test_cancel_token_thread_safe() {
    let token = CancelToken::new();
    let t2 = token.clone();
    let h = thread::spawn(move || { t2.is_cancelled() });
    assert!(!h.join().unwrap());
    token.cancel();
    assert!(token.is_cancelled());
}

#[test]
fn test_cancel_token_reset() {
    let token = CancelToken::new();
    token.cancel();
    assert!(token.is_cancelled());
    token.reset();
    assert!(!token.is_cancelled());
}
