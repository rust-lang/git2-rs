use std::ffi::CString;
use std::marker;
use std::str;

use crate::util::Binding;
use crate::{raw, Buf, Direction, Error};

/// A structure to represent a git [refspec][1].
///
/// Refspecs are currently mainly accessed/created through a `Remote`.
///
/// [1]: http://git-scm.com/book/en/Git-Internals-The-Refspec
pub struct Refspec<'remote> {
    raw: *const raw::git_refspec,
    _marker: marker::PhantomData<&'remote raw::git_remote>,
}

impl<'remote> Refspec<'remote> {
    /// Get the refspec's direction.
    pub fn direction(&self) -> Direction {
        match unsafe { raw::git_refspec_direction(self.raw) } {
            raw::GIT_DIRECTION_FETCH => Direction::Fetch,
            raw::GIT_DIRECTION_PUSH => Direction::Push,
            n => panic!("unknown refspec direction: {}", n),
        }
    }

    /// Get the destination specifier.
    pub fn dst(&self) -> Result<&str, Error> {
        str::from_utf8(self.dst_bytes()).map_err(|e| e.into())
    }

    /// Get the destination specifier, in bytes.
    #[expect(clippy::unwrap_used, reason = "Not yet fixed")]
    pub fn dst_bytes(&self) -> &[u8] {
        unsafe { crate::opt_bytes(self, raw::git_refspec_dst(self.raw)).unwrap() }
    }

    /// Check if a refspec's destination descriptor matches a reference
    pub fn dst_matches(&self, refname: &str) -> bool {
        let Ok(refname) = CString::new(refname) else {
            return false;
        };
        unsafe { raw::git_refspec_dst_matches(self.raw, refname.as_ptr()) == 1 }
    }

    /// Get the source specifier.
    pub fn src(&self) -> Result<&str, Error> {
        str::from_utf8(self.src_bytes()).map_err(|e| e.into())
    }

    /// Get the source specifier, in bytes.
    #[expect(clippy::unwrap_used, reason = "Not yet fixed")]
    pub fn src_bytes(&self) -> &[u8] {
        unsafe { crate::opt_bytes(self, raw::git_refspec_src(self.raw)).unwrap() }
    }

    /// Check if a refspec's source descriptor matches a reference
    pub fn src_matches(&self, refname: &str) -> bool {
        let Ok(refname) = CString::new(refname) else {
            return false;
        };
        unsafe { raw::git_refspec_src_matches(self.raw, refname.as_ptr()) == 1 }
    }

    /// Get the force update setting.
    pub fn is_force(&self) -> bool {
        unsafe { raw::git_refspec_force(self.raw) == 1 }
    }

    /// Get the refspec's string.
    pub fn str(&self) -> Result<&str, Error> {
        str::from_utf8(self.bytes()).map_err(|e| e.into())
    }

    /// Get the refspec's string as a byte array
    #[expect(clippy::unwrap_used, reason = "Not yet fixed")]
    pub fn bytes(&self) -> &[u8] {
        unsafe { crate::opt_bytes(self, raw::git_refspec_string(self.raw)).unwrap() }
    }

    /// Transform a reference to its target following the refspec's rules
    pub fn transform(&self, name: &str) -> Result<Buf, Error> {
        let name = CString::new(name)?;
        let buf = Buf::new();
        unsafe {
            try_call!(raw::git_refspec_transform(
                buf.raw(),
                self.raw,
                name.as_ptr()
            ));
        }
        Ok(buf)
    }

    /// Transform a target reference to its source reference following the refspec's rules
    pub fn rtransform(&self, name: &str) -> Result<Buf, Error> {
        let name = CString::new(name)?;
        let buf = Buf::new();
        unsafe {
            try_call!(raw::git_refspec_rtransform(
                buf.raw(),
                self.raw,
                name.as_ptr()
            ));
        }
        Ok(buf)
    }
}

impl<'remote> Binding for Refspec<'remote> {
    type Raw = *const raw::git_refspec;

    unsafe fn from_raw(raw: *const raw::git_refspec) -> Refspec<'remote> {
        Refspec {
            raw,
            _marker: marker::PhantomData,
        }
    }
    fn raw(&self) -> *const raw::git_refspec {
        self.raw
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn dst_matches_invalid() {
        let (_td, repo) = crate::test::repo_init();
        repo.remote("origin", "https://github.com/rust-lang/git2-rs")
            .expect("Remote added");
        let remote = repo.find_remote("origin").expect("Remote exists");
        let specs: Vec<_> = remote.refspecs().collect();
        assert_eq!(1, specs.len());
        assert_eq!(
            "+refs/heads/*:refs/remotes/origin/*",
            specs[0].str().expect("Valid string")
        );

        assert!(!specs[0].dst_matches("ab\x0012"));
    }

    #[test]
    fn src_matches_invalid() {
        let (_td, repo) = crate::test::repo_init();
        repo.remote("origin", "https://github.com/rust-lang/git2-rs")
            .expect("Remote added");
        let remote = repo.find_remote("origin").expect("Remote exists");
        let specs: Vec<_> = remote.refspecs().collect();
        assert_eq!(1, specs.len());
        assert_eq!(
            "+refs/heads/*:refs/remotes/origin/*",
            specs[0].str().expect("Valid string")
        );

        assert!(!specs[0].src_matches("ab\x0012"));
    }

    #[test]
    fn transform_invalid() {
        let (_td, repo) = crate::test::repo_init();
        repo.remote("origin", "https://github.com/rust-lang/git2-rs")
            .expect("Remote added");
        let remote = repo.find_remote("origin").expect("Remote exists");
        let specs: Vec<_> = remote.refspecs().collect();
        assert_eq!(1, specs.len());
        assert_eq!(
            "+refs/heads/*:refs/remotes/origin/*",
            specs[0].str().expect("Valid string")
        );

        // Cannot use unwrap_err() because Buf does not implement Debug
        let result = match specs[0].transform("ab\x0012") {
            Ok(_) => panic!("Expected an err"),
            Err(e) => e,
        };
        assert_eq!(
            crate::Error::from_str(
                "data contained a nul byte that could not be represented as a string"
            ),
            result,
        );
    }

    #[test]
    fn rtransform_invalid() {
        let (_td, repo) = crate::test::repo_init();
        repo.remote("origin", "https://github.com/rust-lang/git2-rs")
            .expect("Remote added");
        let remote = repo.find_remote("origin").expect("Remote exists");
        let specs: Vec<_> = remote.refspecs().collect();
        assert_eq!(1, specs.len());
        assert_eq!(
            "+refs/heads/*:refs/remotes/origin/*",
            specs[0].str().expect("Valid string")
        );

        // Cannot use unwrap_err() because Buf does not implement Debug
        let result = match specs[0].rtransform("ab\x0012") {
            Ok(_) => panic!("Expected an err"),
            Err(e) => e,
        };
        assert_eq!(
            crate::Error::from_str(
                "data contained a nul byte that could not be represented as a string"
            ),
            result,
        );
    }
}
