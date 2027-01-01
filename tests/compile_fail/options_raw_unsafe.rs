use git2::{CherrypickOptions, RevertOptions, StashApplyOptions};

fn main() {
    let mut stash = StashApplyOptions::new();
    let _ = stash.raw();

    let mut cherrypick = CherrypickOptions::new();
    let _ = cherrypick.raw();

    let mut revert = RevertOptions::new();
    let _ = revert.raw();
}
