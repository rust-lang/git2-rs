// Regression tests for https://github.com/rust-lang/git2-rs/issues/1385

#[forbid(unsafe_code)]

use git2::{DiffOptions, Pathspec, PathspecFlags, Repository};

fn main() {
    let repo = Repository::init("temp_dir").unwrap();
    let pathspec = Pathspec::new(["*.txt"]).unwrap();

    let matches = {
        let mut opts = DiffOptions::new();
        let diff = repo.diff_tree_to_workdir(None, Some(opts.include_untracked(true))).unwrap();
        pathspec.match_diff(&diff, PathspecFlags::DEFAULT).unwrap()
    };
    // diff goes out of scope
    // but the match list's lifetime is not bounded to diff

    // removing temp_dir, not necessary to trigger UAF
    let _ = std::fs::remove_dir_all("temp_dir");

    // triggers UAF
    let _ = matches.diff_entry(0);
}
