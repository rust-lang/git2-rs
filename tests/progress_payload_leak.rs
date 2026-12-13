//! Regression tests for leaked progress payloads (#1347, #1348).
//!
//! These install a counting global allocator, so they live in their own test
//! binary. Allocations are counted per thread, which keeps other tests running
//! in parallel from disturbing the numbers.

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::path::Path;

use git2::{Indexer, Repository};

struct CountingAlloc;

thread_local! {
    static LIVE: Cell<isize> = const { Cell::new(0) };
}

fn bump(delta: isize) {
    let _ = LIVE.try_with(|live| live.set(live.get() + delta));
}

unsafe impl GlobalAlloc for CountingAlloc {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        bump(1);
        unsafe { System.alloc(layout) }
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        bump(1);
        unsafe { System.alloc_zeroed(layout) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        bump(-1);
        unsafe { System.dealloc(ptr, layout) }
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        unsafe { System.realloc(ptr, layout, new_size) }
    }
}

#[global_allocator]
static ALLOC: CountingAlloc = CountingAlloc;

const CALLS: isize = 100;

/// Runs `f` `CALLS` times and returns how many heap blocks it left behind.
fn blocks_left_by(mut f: impl FnMut()) -> isize {
    // Warm up anything that is allocated once and cached.
    f();
    f();
    let before = LIVE.with(Cell::get);
    for _ in 0..CALLS {
        f();
    }
    LIVE.with(Cell::get) - before
}

#[test]
fn packbuilder_write_frees_progress_payload() {
    let td = tempfile::TempDir::new().unwrap();
    let repo = Repository::init_bare(td.path()).unwrap();
    let oid = repo.blob(b"hello").unwrap();
    let out = td.path().join("packs");
    std::fs::create_dir(&out).unwrap();
    let missing = td.path().join("missing").join("dir");

    // A pack builder can only be written once, so use a fresh one per call.
    let write = |path: &Path| {
        let mut pb = repo.packbuilder().unwrap();
        pb.insert_object(oid, None).unwrap();
        pb.write(path, 0)
    };

    let left = blocks_left_by(|| write(&out).unwrap());
    assert_eq!(left, 0, "successful write left {left} blocks behind");

    let left = blocks_left_by(|| assert!(write(&missing).is_err()));
    assert_eq!(left, 0, "failing write left {left} blocks behind");
}

#[test]
fn failing_indexer_new_frees_progress_payload() {
    let td = tempfile::TempDir::new().unwrap();
    let missing = td.path().join("missing").join("dir");

    let left =
        blocks_left_by(|| assert!(Indexer::new(None, Path::new(&missing), 0, false).is_err()));
    assert_eq!(left, 0, "failing Indexer::new left {left} blocks behind");
}
