mod support;

use std::sync::atomic::{AtomicBool, Ordering};

fn main() {
    static LOGGED: AtomicBool = AtomicBool::new(false);
    let mut handle = curl::easy::Easy::new();
    handle.proxy("").unwrap();
    handle.verbose(true).unwrap();
    handle
        .debug_function(|_, _| LOGGED.store(true, Ordering::Relaxed))
        .unwrap();
    unsafe { git2_curl::register(handle) };

    support::clone_and_fetch();
    assert!(LOGGED.load(Ordering::Relaxed));
}
