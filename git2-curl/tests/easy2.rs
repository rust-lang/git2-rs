mod support;

use curl::easy::{Easy, Easy2};
use git2_curl::GitHttpHandler;

#[test]
fn clone_and_fetch_with_easy2() {
    let mut handle = Easy2::new(GitHttpHandler::default());
    handle.proxy("").unwrap();
    unsafe {
        git2_curl::register2(handle);
        git2_curl::register(Easy::new());
    }

    support::clone_and_fetch();
}
