mod support;

use curl::easy::{Easy, Easy2};
use git2_curl::GitHttpHandler;
use std::sync::atomic::{AtomicBool, Ordering};

#[test]
fn clone_and_fetch_with_easy2() {
    static LOGGED: AtomicBool = AtomicBool::new(false);
    let mut handle = Easy2::new(GitHttpHandler::default());
    handle.proxy("").unwrap();
    handle.verbose(true).unwrap();
    handle
        .get_mut()
        .debug_function(|_, _| LOGGED.store(true, Ordering::Relaxed));
    unsafe {
        git2_curl::register2(handle);
        git2_curl::register(Easy::new());
    }

    support::clone_and_fetch();
    assert!(LOGGED.load(Ordering::Relaxed));
}
