mod support;

fn main() {
    let mut handle = curl::easy::Easy::new();
    handle.proxy("").unwrap();
    unsafe { git2_curl::register(handle) };

    support::clone_and_fetch();
}
