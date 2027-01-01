use std::mem;

use crate::build::CheckoutBuilder;
use crate::merge::MergeOptions;
use crate::raw;
use std::ptr;

/// Options to specify when cherry picking
pub struct CherrypickOptions<'cb> {
    mainline: u32,
    checkout_builder: Option<CheckoutBuilder<'cb>>,
    merge_opts: Option<MergeOptions>,
}

impl<'cb> CherrypickOptions<'cb> {
    /// Creates a default set of cherrypick options
    pub fn new() -> CherrypickOptions<'cb> {
        CherrypickOptions {
            mainline: 0,
            checkout_builder: None,
            merge_opts: None,
        }
    }

    /// Set the mainline value
    ///
    /// For merge commits, the "mainline" is treated as the parent.
    pub fn mainline(&mut self, mainline: u32) -> &mut Self {
        self.mainline = mainline;
        self
    }

    /// Set the checkout builder
    pub fn checkout_builder(&mut self, cb: CheckoutBuilder<'cb>) -> &mut Self {
        self.checkout_builder = Some(cb);
        self
    }

    /// Set the merge options
    pub fn merge_opts(&mut self, merge_opts: MergeOptions) -> &mut Self {
        self.merge_opts = Some(merge_opts);
        self
    }

    /// Obtain the raw struct.
    ///
    /// # Safety
    ///
    /// The returned options contain interior pointers into this structure and
    /// checkout callback function pointers (`checkout_opts.progress_cb` and
    /// `checkout_opts.notify_cb`) that cast their payload arguments back to
    /// internal Rust types without validation. The caller must ensure that the
    /// returned options are not used after this `CherrypickOptions` is moved,
    /// modified, or dropped, and that any callback function pointer in
    /// `checkout_opts` is only invoked with the matching payload pointer
    /// populated by this call (for example, by passing the options to libgit2).
    pub unsafe fn raw(&mut self) -> raw::git_cherrypick_options {
        let mut checkout_opts: raw::git_checkout_options = unsafe { mem::zeroed() };
        unsafe {
            raw::git_checkout_options_init(&mut checkout_opts, raw::GIT_CHECKOUT_OPTIONS_VERSION);
        }
        if let Some(ref mut cb) = self.checkout_builder {
            unsafe { cb.configure(&mut checkout_opts) };
        }

        let mut merge_opts: raw::git_merge_options = unsafe { mem::zeroed() };
        unsafe {
            raw::git_merge_options_init(&mut merge_opts, raw::GIT_MERGE_OPTIONS_VERSION);
        }
        if let Some(ref opts) = self.merge_opts {
            unsafe {
                ptr::copy(opts.raw(), &mut merge_opts, 1);
            }
        }

        let mut cherrypick_opts: raw::git_cherrypick_options = unsafe { mem::zeroed() };
        unsafe {
            raw::git_cherrypick_options_init(
                &mut cherrypick_opts,
                raw::GIT_CHERRYPICK_OPTIONS_VERSION,
            );
        }
        cherrypick_opts.mainline = self.mainline;
        cherrypick_opts.checkout_opts = checkout_opts;
        cherrypick_opts.merge_opts = merge_opts;

        cherrypick_opts
    }
}

impl<'cb> Default for CherrypickOptions<'cb> {
    /// Creates a default set of cherrypick options
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::CherrypickOptions;
    use crate::raw;

    #[test]
    fn raw_signature() {
        let _: unsafe fn(&mut CherrypickOptions<'static>) -> raw::git_cherrypick_options =
            CherrypickOptions::raw;
    }
}
