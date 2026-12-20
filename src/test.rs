use std::fs::{self, File};
use std::io;
use std::path::{Path, PathBuf};
#[cfg(unix)]
use std::ptr;
use std::time::{Duration, SystemTime};
use tempfile::TempDir;
use url::Url;

use crate::{Branch, ObjectFormat, Oid, Repository, RepositoryInitOptions};

macro_rules! t {
    ($e:expr) => {
        match $e {
            Ok(e) => e,
            Err(e) => panic!("{} failed with {}", stringify!($e), e),
        }
    };
}

fn repo_init_ext(format: ObjectFormat) -> (TempDir, Repository) {
    let td = TempDir::new().unwrap();
    let mut opts = RepositoryInitOptions::new();
    opts.initial_head("main").expect("valid initial head");
    opts.object_format(format);
    let repo = Repository::init_opts(td.path(), &opts).unwrap();
    {
        let mut config = repo.config().unwrap();
        config.set_str("user.name", "name").unwrap();
        config.set_str("user.email", "email").unwrap();
        let mut index = repo.index().unwrap();
        let id = index.write_tree().unwrap();

        let tree = repo.find_tree(id).unwrap();
        let sig = repo.signature().unwrap();
        repo.commit(Some("HEAD"), &sig, &sig, "initial\n\nbody", &tree, &[])
            .unwrap();
    }
    (td, repo)
}

pub fn repo_init() -> (TempDir, Repository) {
    repo_init_ext(ObjectFormat::Sha1)
}

pub fn repo_init_sha256() -> (TempDir, Repository) {
    repo_init_ext(ObjectFormat::Sha256)
}

pub fn commit(repo: &Repository) -> (Oid, Oid) {
    let mut index = t!(repo.index());
    let root = repo.path().parent().unwrap();
    t!(File::create(root.join("foo")));
    t!(index.add_path(Path::new("foo")));

    let tree_id = t!(index.write_tree());
    let tree = t!(repo.find_tree(tree_id));
    let sig = t!(repo.signature());
    let head_id = t!(repo.refname_to_id("HEAD"));
    let parent = t!(repo.find_commit(head_id));
    let commit = t!(repo.commit(Some("HEAD"), &sig, &sig, "commit", &tree, &[&parent]));
    (commit, tree_id)
}

/// Stages `name` and then changes its mtime but not its content,
/// so the index holds stale stat data for it.
///
/// Returns the mtime seconds the index holds and the file now has.
pub fn stage_with_stale_stat(repo: &Repository, name: &str) -> (i32, i32) {
    let staged = 1_000_000_000;
    let current = 1_100_000_000;
    let set_mtime = |path: &Path, secs: i32| {
        let mtime = SystemTime::UNIX_EPOCH + Duration::from_secs(secs as u64);
        t!(t!(File::options().write(true).open(path)).set_modified(mtime));
    };

    let path = repo.workdir().unwrap().join(name);
    t!(fs::write(&path, name));
    set_mtime(&path, staged);
    let mut index = t!(repo.index());
    t!(index.add_path(Path::new(name)));
    t!(index.write());
    set_mtime(&path, current);
    (staged, current)
}

pub fn path2url(path: &Path) -> String {
    Url::from_file_path(path).unwrap().to_string()
}

pub fn worktrees_env_init(repo: &Repository) -> (TempDir, Branch<'_>) {
    let oid = repo.head().unwrap().target().unwrap();
    let commit = repo.find_commit(oid).unwrap();
    let branch = repo.branch("wt-branch", &commit, true).unwrap();
    let wtdir = TempDir::new().unwrap();
    (wtdir, branch)
}

#[cfg(windows)]
pub fn realpath(original: &Path) -> io::Result<PathBuf> {
    Ok(original.canonicalize()?.to_path_buf())
}
#[cfg(unix)]
pub fn realpath(original: &Path) -> io::Result<PathBuf> {
    use libc::c_char;
    use std::ffi::{CStr, CString, OsString};
    use std::os::unix::prelude::*;
    extern "C" {
        fn realpath(name: *const c_char, resolved: *mut c_char) -> *mut c_char;
    }

    let cstr = CString::new(original.as_os_str().as_bytes())?;
    let ptr = unsafe { realpath(cstr.as_ptr(), ptr::null_mut()) };
    if ptr.is_null() {
        return Err(io::Error::last_os_error());
    }
    let bytes = unsafe { CStr::from_ptr(ptr) }.to_bytes().to_vec();
    unsafe {
        libc::free(ptr as *mut _);
    }
    Ok(PathBuf::from(OsString::from_vec(bytes)))
}
