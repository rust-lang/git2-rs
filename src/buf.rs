use std::cell::UnsafeCell;
use std::ops::{Deref, DerefMut};
use std::ptr;
use std::slice;
use std::str;

use crate::raw;
use crate::util::Binding;
use crate::Error;

/// A structure to wrap an intermediate buffer used by libgit2.
///
/// A buffer can be thought of a `Vec<u8>`, but the `Vec` type is not used to
/// avoid copying data back and forth.
pub struct Buf {
    raw: UnsafeCell<raw::git_buf>,
}

impl Default for Buf {
    fn default() -> Self {
        Self::new()
    }
}

impl Buf {
    /// Creates a new empty buffer.
    pub fn new() -> Buf {
        crate::init();
        Buf {
            raw: UnsafeCell::new(raw::git_buf {
                ptr: ptr::null_mut(),
                size: 0,
                reserved: 0,
            }),
        }
    }

    /// Attempt to view this buffer as a string slice.
    pub fn as_str(&self) -> Result<&str, Error> {
        str::from_utf8(self).map_err(|e| e.into())
    }
}

impl Deref for Buf {
    type Target = [u8];
    fn deref(&self) -> &[u8] {
        unsafe {
            let ptr = (*self.raw.get()).ptr;
            if ptr.is_null() {
                return &[];
            }
            let size = (*self.raw.get()).size as usize;
            slice::from_raw_parts(ptr as *const u8, size)
        }
    }
}

impl DerefMut for Buf {
    fn deref_mut(&mut self) -> &mut [u8] {
        let raw = self.raw.get_mut();
        if raw.ptr.is_null() {
            return &mut [];
        }
        unsafe { slice::from_raw_parts_mut(raw.ptr as *mut u8, raw.size as usize) }
    }
}

impl Binding for Buf {
    type Raw = *mut raw::git_buf;
    unsafe fn from_raw(raw: *mut raw::git_buf) -> Buf {
        Buf {
            raw: UnsafeCell::new(*raw),
        }
    }
    fn raw(&self) -> *mut raw::git_buf {
        self.raw.get()
    }
}

impl Drop for Buf {
    fn drop(&mut self) {
        unsafe { raw::git_buf_dispose(self.raw.get_mut()) }
    }
}

#[test]
fn empty_buf() {
    let mut buf = Buf::new();
    let x: &[u8] = &buf;
    assert_eq!(x.len(), 0);
    let x: &mut [u8] = &mut buf;
    assert_eq!(x.len(), 0);
}

#[test]
fn buf_raw_mutation_via_shared_ref() {
    // Pure-Rust aliasing regression test for #1311 (Miri-compatible):
    // libgit2 mutates `git_buf` through the `*mut raw::git_buf` returned by
    // `Binding::raw(&self)`.
    let mut backing = *b"hello world\0";
    let buf = Buf {
        raw: UnsafeCell::new(raw::git_buf {
            ptr: ptr::null_mut(),
            size: 0,
            reserved: 0,
        }),
    };
    unsafe {
        let raw_ptr = buf.raw();
        (*raw_ptr).ptr = backing.as_mut_ptr().cast();
        (*raw_ptr).size = 11;
        (*raw_ptr).reserved = backing.len();
    }
    assert_eq!(&*buf, b"hello world");
    assert_eq!(buf.as_str().unwrap(), "hello world");
    // Avoid calling `git_buf_dispose` on stack-backed memory.
    std::mem::forget(buf);
}
