use std::ffi::CStr;
use std::path::Path;
use std::{io, marker, mem, ptr};

use libc::c_void;

use crate::odb::{write_pack_progress_cb, OdbPackwriterCb};
use crate::util::Binding;
use crate::ObjectFormat;
use crate::{raw, Error, IntoCString, Odb};

/// Struct representing the progress by an in-flight transfer.
pub struct Progress<'a> {
    pub(crate) raw: ProgressState,
    pub(crate) _marker: marker::PhantomData<&'a raw::git_indexer_progress>,
}

pub(crate) enum ProgressState {
    Borrowed(*const raw::git_indexer_progress),
    Owned(raw::git_indexer_progress),
}

/// Callback to be invoked while indexing is in progress.
///
/// This callback will be periodically called with updates to the progress of
/// the indexing so far. The return value indicates whether the indexing or
/// transfer should continue. A return value of `false` will cancel the
/// indexing or transfer.
///
/// * `progress` - the progress being made so far.
pub type IndexerProgress<'a> = dyn FnMut(Progress<'_>) -> bool + 'a;

impl<'a> Progress<'a> {
    /// Number of objects in the packfile being downloaded
    pub fn total_objects(&self) -> usize {
        unsafe { (*self.raw()).total_objects as usize }
    }
    /// Received objects that have been hashed
    pub fn indexed_objects(&self) -> usize {
        unsafe { (*self.raw()).indexed_objects as usize }
    }
    /// Objects which have been downloaded
    pub fn received_objects(&self) -> usize {
        unsafe { (*self.raw()).received_objects as usize }
    }
    /// Locally-available objects that have been injected in order to fix a thin
    /// pack.
    pub fn local_objects(&self) -> usize {
        unsafe { (*self.raw()).local_objects as usize }
    }
    /// Number of deltas in the packfile being downloaded
    pub fn total_deltas(&self) -> usize {
        unsafe { (*self.raw()).total_deltas as usize }
    }
    /// Received deltas that have been hashed.
    pub fn indexed_deltas(&self) -> usize {
        unsafe { (*self.raw()).indexed_deltas as usize }
    }
    /// Size of the packfile received up to now
    pub fn received_bytes(&self) -> usize {
        unsafe { (*self.raw()).received_bytes as usize }
    }

    /// Convert this to an owned version of `Progress`.
    pub fn to_owned(&self) -> Progress<'static> {
        Progress {
            raw: ProgressState::Owned(unsafe { *self.raw() }),
            _marker: marker::PhantomData,
        }
    }
}

impl<'a> Binding for Progress<'a> {
    type Raw = *const raw::git_indexer_progress;
    unsafe fn from_raw(raw: *const raw::git_indexer_progress) -> Progress<'a> {
        Progress {
            raw: ProgressState::Borrowed(raw),
            _marker: marker::PhantomData,
        }
    }

    fn raw(&self) -> *const raw::git_indexer_progress {
        match self.raw {
            ProgressState::Borrowed(raw) => raw,
            ProgressState::Owned(ref raw) => raw as *const _,
        }
    }
}

/// A stream to write and index a packfile
///
/// This is equivalent to [`crate::OdbPackwriter`], but allows to store the pack
/// and index at an arbitrary path. It also does not require access to an object
/// database if, and only if, the pack file is self-contained (i.e. not "thin").
/// Without an ODB, thin packs that require external delta bases are rejected
/// when [`Indexer::commit`] resolves the pending deltas.
pub struct Indexer<'odb> {
    raw: *mut raw::git_indexer,
    progress: raw::git_indexer_progress,
    progress_payload_ptr: *mut OdbPackwriterCb<'odb>,
    // libgit2's git_indexer stores a bare git_odb pointer (it does not addref
    // it), so keep the Rust borrow alive for as long as the indexer exists.
    _odb: Option<&'odb Odb<'odb>>,
}

impl<'odb> Indexer<'odb> {
    /// Create a new indexer
    ///
    /// The [`Odb`] is used to resolve base objects when fixing thin packs.
    /// libgit2 stores a bare `git_odb *` without taking a reference, so a
    /// `Some(&odb)` borrow must outlive the indexer.
    ///
    /// Pass `None` when the pack is self-contained: libgit2 accepts a NULL ODB,
    /// but it cannot resolve a thin pack's external bases. Such a pack is
    /// rejected when [`Indexer::commit`] resolves the pending deltas, with
    /// "cannot fix a thin pack without an ODB".
    ///
    /// `verify` controls object connectivity checks. When `true`, every object
    /// referenced by the pack must be present in the pack or resolvable through
    /// the ODB; a missing external object makes the commit fail. When `false`,
    /// connectivity checks are skipped.
    ///
    /// `path` is the directory where the packfile should be stored.
    ///
    /// `mode` is the permissions to use for the output files, use `0` for defaults.
    ///
    /// This creates an indexer assuming SHA1 object format. Use
    /// [`Indexer::new_ext`] to specify a different format.
    pub fn new(
        odb: Option<&'odb Odb<'odb>>,
        path: &Path,
        mode: u32,
        verify: bool,
    ) -> Result<Self, Error> {
        Self::new_ext(odb, path, mode, verify, ObjectFormat::Sha1)
    }

    /// Creates a new indexer with a specific object format.
    ///
    /// See [`Indexer::new`] for more details.
    pub fn new_ext(
        odb: Option<&'odb Odb<'odb>>,
        path: &Path,
        mode: u32,
        verify: bool,
        format: ObjectFormat,
    ) -> Result<Self, Error> {
        crate::init();
        let path = path.into_c_string()?;

        let odb_ref = odb;
        let odb = odb_ref.map(Binding::raw).unwrap_or_else(ptr::null_mut);

        let mut out = ptr::null_mut();
        let progress_cb: raw::git_indexer_progress_cb = Some(write_pack_progress_cb);

        let mut opts = unsafe { mem::zeroed() };
        unsafe {
            try_call!(raw::git_indexer_options_init(
                &mut opts,
                raw::GIT_INDEXER_OPTIONS_VERSION
            ));
        }

        // Allocated only after the last early return above. From here on it is
        // freed either below, if `git_indexer_new` fails, or in `Drop`.
        let progress_payload = Box::new(OdbPackwriterCb { cb: None });
        let progress_payload_ptr = Box::into_raw(progress_payload);

        opts.progress_cb = progress_cb;
        opts.progress_cb_payload = progress_payload_ptr as *mut c_void;
        opts.verify = verify.into();
        opts.mode = mode;
        opts.oid_type = format.raw();
        opts.odb = odb;
        let rc = unsafe { raw::git_indexer_new(&mut out, path.as_ptr(), &mut opts) };
        if let Err(e) = crate::call::c_try(rc) {
            // SAFETY: the pointer comes from `Box::into_raw` above, and libgit2
            // does not keep the payload when it fails to create the indexer.
            drop(unsafe { Box::from_raw(progress_payload_ptr) });
            crate::panic::check();
            return Err(e);
        }

        Ok(Self {
            raw: out,
            progress: Default::default(),
            progress_payload_ptr,
            _odb: odb_ref,
        })
    }

    /// Finalize the pack and index
    ///
    /// Resolves any pending deltas and writes out the index file. The returned
    /// string is the hexadecimal checksum of the packfile, which is also used
    /// to name the pack and index files (`pack-<checksum>.pack` and
    /// `pack-<checksum>.idx` respectively).
    pub fn commit(mut self) -> Result<String, Error> {
        unsafe {
            try_call!(raw::git_indexer_commit(self.raw, &mut self.progress));
        }

        let name = unsafe { CStr::from_ptr(raw::git_indexer_name(self.raw)) };
        Ok(name.to_str().expect("pack name not utf8").to_owned())
    }

    /// The callback through which progress is monitored. Be aware that this is
    /// called inline, so performance may be affected.
    pub fn progress<F>(&mut self, cb: F) -> &mut Self
    where
        F: FnMut(Progress<'_>) -> bool + 'odb,
    {
        let progress_payload =
            unsafe { &mut *(self.progress_payload_ptr as *mut OdbPackwriterCb<'_>) };
        progress_payload.cb = Some(Box::new(cb) as Box<IndexerProgress<'odb>>);

        self
    }
}

impl io::Write for Indexer<'_> {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        let ptr = buf.as_ptr() as *mut c_void;
        let len = buf.len();
        let res = unsafe { raw::git_indexer_append(self.raw, ptr, len, &mut self.progress) };
        if res < 0 {
            Err(io::Error::other(Error::last_error(res)))
        } else {
            Ok(buf.len())
        }
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

impl Drop for Indexer<'_> {
    fn drop(&mut self) {
        unsafe {
            raw::git_indexer_free(self.raw);
            drop(Box::from_raw(self.progress_payload_ptr))
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::{Buf, Indexer};
    use std::io::prelude::*;

    #[test]
    fn indexer() {
        let (_td, repo_source) = crate::test::repo_init();
        let (_td, repo_target) = crate::test::repo_init();

        let mut progress_called = false;

        // Create an in-memory packfile
        let mut builder = t!(repo_source.packbuilder());
        let mut buf = Buf::new();
        let (commit_source_id, _tree) = crate::test::commit(&repo_source);
        t!(builder.insert_object(commit_source_id, None));
        t!(builder.write_buf(&mut buf));

        // Write it to the standard location in the target repo, but via indexer
        let odb = repo_source.odb().unwrap();
        let mut indexer = Indexer::new(
            Some(&odb),
            repo_target.path().join("objects").join("pack").as_path(),
            0o644,
            true,
        )
        .unwrap();
        indexer.progress(|_| {
            progress_called = true;
            true
        });
        let expected_len = buf.len();
        let written_bytes = indexer.write(&buf).unwrap();
        assert_eq!(expected_len, written_bytes);
        indexer.commit().unwrap();

        // Assert that target repo picks it up as valid
        let commit_target = repo_target.find_commit(commit_source_id).unwrap();
        assert_eq!(commit_target.id(), commit_source_id);
        assert!(progress_called);
    }

    #[test]
    fn indexer_sha256() {
        let (_td, repo_source) = crate::test::repo_init_sha256();
        let (_td, repo_target) = crate::test::repo_init_sha256();

        let mut progress_called = false;

        // Create an in-memory packfile
        let mut builder = t!(repo_source.packbuilder());
        let mut buf = Buf::new();
        let (commit_source_id, _tree) = crate::test::commit(&repo_source);
        t!(builder.insert_object(commit_source_id, None));
        t!(builder.write_buf(&mut buf));

        // Write it to the standard location in the target repo, but via indexer
        let odb = repo_source.odb().unwrap();
        let mut indexer = Indexer::new_ext(
            Some(&odb),
            repo_target.path().join("objects").join("pack").as_path(),
            0o644,
            true,
            crate::ObjectFormat::Sha256,
        )
        .unwrap();
        indexer.progress(|_| {
            progress_called = true;
            true
        });
        let expected_len = buf.len();
        let written_bytes = indexer.write(&buf).unwrap();
        assert_eq!(expected_len, written_bytes);
        indexer.commit().unwrap();

        // Assert that target repo picks it up as valid
        let commit_target = repo_target.find_commit(commit_source_id).unwrap();
        assert_eq!(commit_target.id(), commit_source_id);
        assert!(progress_called);
    }
}
