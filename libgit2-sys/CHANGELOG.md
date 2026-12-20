# Changelog

## 0.19.0+2.0.0 - 2026-12-20
[0.18.9...0.19.0](https://github.com/rust-lang/git2-rs/compare/libgit2-sys-0.18.9+1.9.8...libgit2-sys-0.19.0+2.0.0)

### Added

- Added bindings for these libgit2 APIs:
  - `git_config_backend_from_string`
  - `git_config_backend_memory_options`
  - `git_credential_free`
  - `git_credential_get_username`
  - `git_credential_userpass_plaintext`
  - `git_filter_list`
  - `git_remote_connect_options_dispose`
  - `git_transport_remote_connect_options`
  - `git_transport_smart_certificate_check`
  - `git_transport_smart_credentials`
  <!-- -->
  [#1249](https://github.com/rust-lang/git2-rs/pull/1249)
  [#1363](https://github.com/rust-lang/git2-rs/pull/1363)
  [#1387](https://github.com/rust-lang/git2-rs/pull/1387)
- Added bindings for these libgit2 2.0 APIs:
  - `git_diff_from_buffer_ext`
  - `GIT_FEATURE_AUTH_NEGOTIATE`
  - `GIT_FEATURE_AUTH_NTLM`
  - `GIT_FEATURE_COMPRESSION`
  - `GIT_FEATURE_HTTP`
  - `GIT_FEATURE_HTTP_PARSER`
  - `GIT_FEATURE_I18N`
  - `GIT_FEATURE_REGEX`
  - `GIT_FEATURE_SHA1`
  - `GIT_FEATURE_SHA256`
  - `git_index_new_ext`
  - `git_index_open_ext`
  - `git_index_options_init`
  - `git_index_update_t` and its `GIT_INDEX_UPDATE_*` constants
  - `git_object_id_from_buffer`
  - `git_object_id_from_file`
  - `git_object_id_options`
  - `git_object_id_options_init`
  - `GIT_OBJECT_ID_OPTIONS_VERSION`
  - `git_object_type_is_valid`
  - `git_odb_new_ext`
  - `git_odb_open_ext`
  - `git_oid_from_prefix`
  - `git_oid_from_raw`
  - `git_oid_from_string`
  - `git_refdb_backend_init_flag_t` and its `GIT_REFDB_BACKEND_INIT_*` constants
  - `git_refdb_mode_t`
  - `git_refdb_t` and its `GIT_REFDB_*` constants
  - `git_repository_init_options::refdb_type`
  - `git_repository_new_ext`
  - `git_status_cb`
  - `GIT_STATUS_EXCLUDE_UNTRACKED`
  - `GIT_STATUS_FIND_COPIES`
  - `GIT_STATUS_INDEX_COPIED`
  - `git_status_options::renames`
  - `GIT_STATUS_RENAMES_ALL`
  - `GIT_STATUS_RENAMES_DEFAULT`
  - `GIT_STATUS_RENAMES_NONE`
  - `git_status_renames_t`
  - `GIT_STATUS_WORKDIR_COPIED`
  - `git_status_workdir_foreach`
  <!-- -->
  [#1363](https://github.com/rust-lang/git2-rs/pull/1363)
  [#1396](https://github.com/rust-lang/git2-rs/pull/1396)
- Added bindings for these libgit2 APIs, deprecating the ones they replace.
  The deprecated bindings will be removed in a future release:
  - `git_blame_hunk_byindex`, replacing `git_blame_get_hunk_byindex`
  - `git_blame_hunk_byline`, replacing `git_blame_get_hunk_byline`
  - `git_blame_hunkcount`, replacing `git_blame_get_hunk_count`
  - `git_blame_options_init`, replacing `git_blame_init_options`
  - `git_blob_create_from_buffer`, replacing `git_blob_create_frombuffer`
  - `git_blob_create_from_disk`, replacing `git_blob_create_fromdisk`
  - `git_blob_create_from_stream`, replacing `git_blob_create_fromstream`
  - `git_blob_create_from_stream_commit`, replacing `git_blob_create_fromstream_commit`
  - `git_blob_create_from_workdir`, replacing `git_blob_create_fromworkdir`
  - `git_checkout_options::payload`, replacing `git_checkout_options::notify_payload`
  - `git_checkout_options::payload`, replacing `git_checkout_options::perfdata_payload`
  - `git_checkout_options::payload`, replacing `git_checkout_options::progress_payload`
  - `git_checkout_options_init`, replacing `git_checkout_init_options`
  - `git_cherrypick_options_init`, replacing `git_cherrypick_init_options`
  - `git_clone_options::payload`, replacing `git_clone_options::remote_cb_payload`
  - `git_clone_options::payload`, replacing `git_clone_options::repository_cb_payload`
  - `git_clone_options_init`, replacing `git_clone_init_options`
  - `git_credential`, replacing `git_cred`
  - `git_credential_acquire_cb`, replacing `git_cred_acquire_cb`
  - `git_credential_default_new`, replacing `git_cred_default_new`
  - `git_credential_has_username`, replacing `git_cred_has_username`
  - `git_credential_sign_cb`, replacing `git_cred_sign_callback`
  - `git_credential_ssh_custom_new`, replacing `git_cred_ssh_custom_new`
  - `git_credential_ssh_interactive_cb`, replacing `git_cred_ssh_interactive_callback`
  - `git_credential_ssh_interactive_new`, replacing `git_cred_ssh_interactive_new`
  - `git_credential_ssh_key_from_agent`, replacing `git_cred_ssh_key_from_agent`
  - `git_credential_ssh_key_memory_new`, replacing `git_cred_ssh_key_memory_new`
  - `git_credential_ssh_key_new`, replacing `git_cred_ssh_key_new`
  - `git_credential_t` and its `GIT_CREDENTIAL_*` constants, replacing `git_credtype_t` and `GIT_CREDTYPE_*`
  - `git_credential_username_new`, replacing `git_cred_username_new`
  - `git_credential_userpass`, replacing `git_cred_userpass`
  - `git_credential_userpass_plaintext_new`, replacing `git_cred_userpass_plaintext_new`
  - `git_diff_find_options_init`, replacing `git_diff_find_init_options`
  - `git_diff_options::update_index`, replacing `GIT_DIFF_UPDATE_INDEX`
  - `git_diff_options_init`, replacing `git_diff_init_options`
  - `GIT_ERROR_SHA`, replacing `GIT_ERROR_SHA1`
  - `git_fetch_options_init`, replacing `git_fetch_init_options`
  - `git_index_add_from_buffer`, replacing `git_index_add_frombuffer`
  - `git_indexer_options::payload`, replacing `git_indexer_options::progress_cb_payload`
  - `git_merge_options_init`, replacing `git_merge_init_options`
  - `git_oidarray_dispose`, replacing `git_oidarray_free`
  - `git_push_transfer_progress_cb`, replacing `git_push_transfer_progress`
  - `git_rebase_options_init`, replacing `git_rebase_init_options`
  - `git_remote_completion_t`, replacing `git_remote_completion_type`
  - `git_repository_init_options_init`, replacing `git_repository_init_init_options`
  - `git_revspec_t` and its `GIT_REVSPEC_*` constants, replacing `git_revparse_mode_t` and `GIT_REVPARSE_*`
  - `git_stash_apply_options::payload`, replacing `git_stash_apply_options::progress_payload`
  - `git_stash_apply_options_init`, replacing `git_stash_apply_init_options`
  - `git_status`, replacing `git_status_list`
  - `GIT_STATUS_DISABLE_PATHSPEC_MATCH`, replacing `GIT_STATUS_OPT_DISABLE_PATHSPEC_MATCH`
  - `git_status_entrycount`, replacing `git_status_list_entrycount`
  - `GIT_STATUS_EXCLUDE_SUBMODULES`, replacing `GIT_STATUS_OPT_EXCLUDE_SUBMODULES`
  - `git_status_free`, replacing `git_status_list_free`
  - `GIT_STATUS_INCLUDE_IGNORED`, replacing `GIT_STATUS_OPT_INCLUDE_IGNORED`
  - `GIT_STATUS_INCLUDE_UNMODIFIED`, replacing `GIT_STATUS_OPT_INCLUDE_UNMODIFIED`
  - `GIT_STATUS_INCLUDE_UNREADABLE`, replacing `GIT_STATUS_OPT_INCLUDE_UNREADABLE`
  - `GIT_STATUS_INCLUDE_UNREADABLE_AS_UNTRACKED`, replacing `GIT_STATUS_OPT_INCLUDE_UNREADABLE_AS_UNTRACKED`
  - `GIT_STATUS_INCLUDE_UNTRACKED`, replacing `GIT_STATUS_OPT_INCLUDE_UNTRACKED`
  - `GIT_STATUS_NO_RELOAD_INDEX`, replacing `GIT_STATUS_OPT_NO_REFRESH`
  - `git_status_options::update_index`, replacing `GIT_STATUS_OPT_UPDATE_INDEX`
  - `git_status_options_init`, replacing `git_status_init_options`
  - `GIT_STATUS_RECURSE_IGNORED_DIRS`, replacing `GIT_STATUS_OPT_RECURSE_IGNORED_DIRS`
  - `GIT_STATUS_RECURSE_UNTRACKED_DIRS`, replacing `GIT_STATUS_OPT_RECURSE_UNTRACKED_DIRS`
  - `GIT_STATUS_RENAMES_FROM_REWRITES`, replacing `GIT_STATUS_OPT_RENAMES_FROM_REWRITES`
  - `GIT_STATUS_RENAMES_HEAD_TO_INDEX`, replacing `GIT_STATUS_OPT_RENAMES_HEAD_TO_INDEX`
  - `GIT_STATUS_RENAMES_INDEX_TO_WORKDIR`, replacing `GIT_STATUS_OPT_RENAMES_INDEX_TO_WORKDIR`
  - `GIT_STATUS_SORT_CASE_INSENSITIVELY`, replacing `GIT_STATUS_OPT_SORT_CASE_INSENSITIVELY`
  - `GIT_STATUS_SORT_CASE_SENSITIVELY`, replacing `GIT_STATUS_OPT_SORT_CASE_SENSITIVELY`
  - `git_status_workdir`, replacing `git_status_list_new`
  - `GIT_STATUS_WORKDIR_DELETED`, replacing `GIT_STATUS_WT_DELETED`
  - `GIT_STATUS_WORKDIR_MODIFIED`, replacing `GIT_STATUS_WT_MODIFIED`
  - `GIT_STATUS_WORKDIR_NEW`, replacing `GIT_STATUS_WT_NEW`
  - `GIT_STATUS_WORKDIR_RENAMED`, replacing `GIT_STATUS_WT_RENAMED`
  - `GIT_STATUS_WORKDIR_TYPECHANGE`, replacing `GIT_STATUS_WT_TYPECHANGE`
  - `GIT_STATUS_WORKDIR_UNREADABLE`, replacing `GIT_STATUS_WT_UNREADABLE`
  - `git_strarray_dispose`, replacing `git_strarray_free`
  - `git_submodule_update_options_init`, replacing `git_submodule_update_init_options`
  - `git_tag_create_from_buffer`, replacing `git_tag_create_frombuffer`
  <!-- -->
  [#1325](https://github.com/rust-lang/git2-rs/pull/1325)
  [#1328](https://github.com/rust-lang/git2-rs/pull/1328)
  [#1396](https://github.com/rust-lang/git2-rs/pull/1396)

### Changed

- ❗ Updated to libgit2 2.0.0.
  A system libgit2 must now be `>=2.0.0, <2.1.0`.
  [#1363](https://github.com/rust-lang/git2-rs/pull/1363)
  [#1396](https://github.com/rust-lang/git2-rs/pull/1396)
- ❗ SHA-256 support is no longer experimental.
  The `unstable-sha256` Cargo feature is removed,
  `git_oid` always has room for a SHA-256 ID and its type,
  and the repository, index, ODB, and diff APIs use `*_ext` variants for object format options.
  [#1363](https://github.com/rust-lang/git2-rs/pull/1363)
- ❗ Changed the signatures of these bindings to match libgit2 2.0:
  - `git_indexer_new` takes the mode and object database through `git_indexer_options`
  - `git_object_rawcontent_is_valid` always takes an object ID type
  - `git_odb_backend_loose` always takes an options pointer
  - `git_odb_backend_one_pack` always takes an options pointer
  - `git_odb_backend_pack` always takes an options pointer
  <!-- -->
  [#1363](https://github.com/rust-lang/git2-rs/pull/1363)
- ❗ `git_refdb_backend` has a new `init` callback after `version`.
  [#1363](https://github.com/rust-lang/git2-rs/pull/1363)
- ❗ Changed these bindings to match libgit2 2.0.0:
  - `git_checkout_progress_cb` returns `c_int`
  - `GIT_DIFF_UPDATE_INDEX` is `c_uint`
  - `git_status_list` is an alias of `git_status`
  - `GIT_STATUS_OPT_RENAMES_HEAD_TO_INDEX` is `git_status_renames_t`
  - `GIT_STATUS_OPT_RENAMES_INDEX_TO_WORKDIR` is `git_status_renames_t`
  - `git_status_opt_t` is renamed to `git_status_option_t`
  - `GIT_STATUS_OPT_UPDATE_INDEX` is `c_uint`
  <!-- -->
  [#1396](https://github.com/rust-lang/git2-rs/pull/1396)
- The vendored build now compiles libgit2's bundled reftable library.
  [#1363](https://github.com/rust-lang/git2-rs/pull/1363)
- ❗ Removed deprecated bindings:
  - `git_indexer_hash`, replaced by `git_indexer_name`
  - `git_odb_backend_malloc`, replaced by `git_odb_backend_data_alloc`
  - `GIT_OID_HEXSZ`, replaced by `GIT_OID_SHA1_HEXSIZE`
  - `git_oid_iszero`, replaced by `git_oid_is_zero`
  - `GIT_OID_RAWSZ`, replaced by `GIT_OID_SHA1_SIZE`
  - `git_packbuilder_hash`, replaced by `git_packbuilder_name`
  - `git_transfer_progress`, replaced by `git_indexer_progress`
  <!-- -->
  [#1326](https://github.com/rust-lang/git2-rs/pull/1326)
  [#1327](https://github.com/rust-lang/git2-rs/pull/1327)
- ❗ Removed bindings that libgit2 2.0 removes or deprecates:
  - `git_config_find_programdata`, which has no replacement
  - `GIT_CONFIG_LEVEL_PROGRAMDATA`, which has no replacement
  - `GIT_OBJECT_OFS_DELTA`, which has no replacement
  - `GIT_OBJECT_REF_DELTA`, which has no replacement
  - `git_object_typeisloose`, replaced by `git_object_type_is_valid`
  - `git_odb_hash`, replaced by `git_object_id_from_buffer`
  - `git_odb_hashfile`, replaced by `git_object_id_from_file`
  - `git_oid_fromraw`, replaced by `git_oid_from_raw`
  - `git_oid_fromstr`, replaced by `git_oid_from_string`
  - `git_oid_fromstrn`, replaced by `git_oid_from_prefix`
  - `git_oid_fromstrp`, replaced by `git_oid_from_string`
  - `GIT_REPOSITORY_INIT_NO_DOTGIT_DIR`, which has no replacement
  <!-- -->
  [#1363](https://github.com/rust-lang/git2-rs/pull/1363)
- Declared the minimum supported Rust version as 1.87.
  [#1277](https://github.com/rust-lang/git2-rs/pull/1277)
- Deprecated these bindings, which will also be removed in a future release:
  - `git_buf_grow`, which has no replacement
  - `git_buf_set`, which has no replacement
  - `git_commit_signing_cb`, replaced by `git_commit_create_cb`
  - `git_diff_format_email`, replaced by `git_email_create_from_diff`
  - `GIT_DIFF_FORMAT_EMAIL_EXCLUDE_SUBJECT_PATCH_MARKER`, replaced by `git_email_create_from_diff`
  - `GIT_DIFF_FORMAT_EMAIL_NONE`, replaced by `git_email_create_from_diff`
  - `git_diff_format_email_options`, replaced by `git_email_create_from_diff`
  - `git_diff_format_email_options_init`, replaced by `git_email_create_from_diff`
  - `GIT_DIFF_FORMAT_EMAIL_OPTIONS_VERSION`, replaced by `git_email_create_from_diff`
  - `git_reference_is_valid_name`, replaced by `git_reference_name_is_valid`
  - `git_remote_is_valid_name`, replaced by `git_remote_name_is_valid`
  - `git_transfer_progress_cb`, replaced by `git_indexer_progress_cb`
  <!-- -->
  [#1325](https://github.com/rust-lang/git2-rs/pull/1325)
  [#1328](https://github.com/rust-lang/git2-rs/pull/1328)
- HTTPS on Apple targets now uses OpenSSL instead of Secure Transport.
  This enables TLS 1.3 and post-quantum cryptography there.
  [#1397](https://github.com/rust-lang/git2-rs/pull/1397)

## 0.18.9+1.9.8 - 2026-12-16
[0.18.8...0.18.9](https://github.com/rust-lang/git2-rs/compare/libgit2-sys-0.18.8+1.9.7...libgit2-sys-0.18.9+1.9.8)

### Changed

- Updated to libgit2 [1.9.8](https://github.com/libgit2/libgit2/releases/tag/v1.9.8).
  This is a security release. Visit the upstream release notes for details.
  [#1393](https://github.com/rust-lang/git2-rs/pull/1393)

## 0.18.8+1.9.7 - 2026-08-21
[0.18.7...0.18.8](https://github.com/rust-lang/git2-rs/compare/libgit2-sys-0.18.7+1.9.6...libgit2-sys-0.18.8+1.9.7)

### Changed

- Updated to libgit2 [1.9.7](https://github.com/libgit2/libgit2/releases/tag/v1.9.7).
  This fixes
  [CVE-2026-5917](https://github.com/libgit2/libgit2/security/advisories/GHSA-xqj4-2j5v-rr75),
  a potential command injection on the remote host
  via unescaped repository paths in the libssh2 SSH transport.

## 0.18.7+1.9.6 - 2026-07-22
[0.18.6...0.18.7](https://github.com/rust-lang/git2-rs/compare/libgit2-sys-0.18.6+1.9.5...libgit2-sys-0.18.7+1.9.6)

### Changed

- Updated to libgit2 [1.9.6](https://github.com/libgit2/libgit2/releases/tag/v1.9.6).
  This fixes SSH known-host loading with an invalid home directory,
  an Android crash when `HOME` is unset,
  and hidden symbol visibility for static builds.

## 0.18.6+1.9.5 - 2026-07-22
[0.18.5...0.18.6](https://github.com/rust-lang/git2-rs/compare/libgit2-sys-0.18.5+1.9.4...libgit2-sys-0.18.6+1.9.5)

### Added

- Added bindings for `GIT_OPT_ADD_SSL_X509_CERT`.
- Added bindings for `GIT_OPT_GET_PACK_MAX_OBJECT_SIZE` and `GIT_OPT_SET_PACK_MAX_OBJECT_SIZE`.

### Changed

- Updated to libgit2 [1.9.5](https://github.com/libgit2/libgit2/releases/tag/v1.9.5).
  This fixes
  [CVE-2026-53583](https://github.com/libgit2/libgit2/security/advisories/GHSA-h7gc-w2gg-p9xp),
  [CVE-2026-53584](https://github.com/libgit2/libgit2/security/advisories/GHSA-cw77-j82w-mchm),
  [CVE-2026-53585](https://github.com/libgit2/libgit2/security/advisories/GHSA-27m5-gxxh-x79j),
  [CVE-2026-53586](https://github.com/libgit2/libgit2/security/advisories/GHSA-2889-x8f6-mc4x),
  [CVE-2026-53587](https://github.com/libgit2/libgit2/security/advisories/GHSA-pm24-4jhq-3xvm),
  and [GHSA-wfx7-g85r-q6vw](https://github.com/libgit2/libgit2/security/advisories/GHSA-wfx7-g85r-q6vw).
- Updated the vendored build to use libgit2's bundled PCRE2 regex backend.

## 0.18.5+1.9.4 - 2026-05-23
[0.18.4...0.18.5](https://github.com/rust-lang/git2-rs/compare/libgit2-sys-0.18.4+1.9.3...libgit2-sys-0.18.5+1.9.4)

### Changed
- Updated to libgit2 [1.9.4](https://github.com/libgit2/libgit2/releases/tag/v1.9.4)
  [#1260](https://github.com/rust-lang/git2-rs/pull/1260)

## 0.18.4+1.9.3 - 2026-05-07
[0.18.3...0.18.4](https://github.com/rust-lang/git2-rs/compare/libgit2-sys-0.18.3+1.9.2...libgit2-sys-0.18.4+1.9.3)

### Changed

- Updated to libgit2 [1.9.3](https://github.com/libgit2/libgit2/releases/tag/v1.9.3)
  [#1242](https://github.com/rust-lang/git2-rs/pull/1242)

### Fixed

- Fixed the signature of `git_config_backend::unlock`.
  Previously the second `c_int` argument was missing
  and the declaration was unusable.
  [#1181](https://github.com/rust-lang/git2-rs/pull/1181)

### Added

- Added experimental SHA256 OID support behind a new `unstable-sha256` Cargo feature.
  This reflects upstream libgit2's `GIT_EXPERIMENTAL_SHA256` feature gate,
  and requires the linked libgit2 C library to be built with the experimental flag.
  When enabled, the build supports linking against a system `libgit2-experimental.so`.
  See the feature description in `Cargo.toml` for ABI-stability caveats.
  [#1201](https://github.com/rust-lang/git2-rs/pull/1201)
- Added binding for `git_repository_oid_type`.
  [#1204](https://github.com/rust-lang/git2-rs/pull/1204)
- Added binding for `git_oid_is_zero`, replacing the deprecated `git_oid_iszero`.
  [#1205](https://github.com/rust-lang/git2-rs/pull/1205)
- Added binding for `git_remote_oid_type`.
  [#1242](https://github.com/rust-lang/git2-rs/pull/1242)
- Added `GIT_REPOSITORY_INIT_RELATIVE_GITLINK` flag.
  [#1242](https://github.com/rust-lang/git2-rs/pull/1242)
- Added bindings for the `git_merge_file_input` API, including `git_merge_file_input_init`.
  [#1210](https://github.com/rust-lang/git2-rs/pull/1210)
- Added bindings for `git_odb_stream` and `git_odb_stream_t`.
  [#1181](https://github.com/rust-lang/git2-rs/pull/1181)
- Added bindings for `git_reference_iterator`.
  [#1181](https://github.com/rust-lang/git2-rs/pull/1181)
- Added bindings for APIs from `git2/sys/config.h`,
  including the missing `iterator` function on `git_config_backend`.
  [#1181](https://github.com/rust-lang/git2-rs/pull/1181)
- Added binding for `git_reference_dup`.
  [#1233](https://github.com/rust-lang/git2-rs/pull/1233)
- Added binding for `git_signature_default_from_env`.
  [#1237](https://github.com/rust-lang/git2-rs/pull/1237)

## 0.18.3+1.9.2 - 2025-12-06
[0.18.2...0.18.3](https://github.com/rust-lang/git2-rs/compare/libgit2-sys-0.18.2+1.9.1...libgit2-sys-0.18.3+1.9.2)

### Changed
- Updated to libgit2 [1.9.2](https://github.com/libgit2/libgit2/releases/tag/v1.9.2)
  [#1195](https://github.com/rust-lang/git2-rs/pull/1195)

  Note that this release fixes two security issues. However, the Rust bindings do not provide direct support for the affected APIs. In particular:
  - The `libgit2-sys` crate does not support building the vendored C library with the `GIT_SSH_EXEC` setting. This will only be an issue if you are binding to a system-provided library built with this setting.
  - The `git2` crate does not support custom SSH credentials. However, the `libgit2-sys` crate does export the `git_cred_ssh_custom_new` C-binding. Any projects using the C bindings directly are affected.

## 0.18.2+1.9.1 - 2025-06-21
[0.18.1...0.18.2](https://github.com/rust-lang/git2-rs/compare/libgit2-sys-0.18.1+1.9.0...libgit2-sys-0.18.2+1.9.1)

### Changed
- Updated to libgit2 [1.9.1](https://github.com/libgit2/libgit2/releases/tag/v1.9.1)
  [#1169](https://github.com/rust-lang/git2-rs/pull/1169)

## 0.18.1+1.9.0 - 2025-03-17
[0.18.0...0.18.1](https://github.com/rust-lang/git2-rs/compare/libgit2-sys-0.18.0+1.9.0...libgit2-sys-0.18.1+1.9.0)

### Added

- Added binding for `git_branch_upstream_merge`
  [#1131](https://github.com/rust-lang/git2-rs/pull/1131)
- Added bindings for `git_merge_file_options` and `git_merge_file_result`, `git_merge_file_options_init`, `git_merge_file_from_index`, `git_merge_file_result_free`, and updated `git_merge_file_flag_t`.
  [#1062](https://github.com/rust-lang/git2-rs/pull/1062)

### Fixed

- Fixed linking to advapi32 on Windows for recent nightly versions of Rust.
  [#1143](https://github.com/rust-lang/git2-rs/pull/1143)

## 0.18.0+1.9.0 - 2025-01-04
[0.16.2...0.17.0](https://github.com/rust-lang/git2-rs/compare/libgit2-sys-0.17.0+1.8.1...libgit2-sys-0.18.0+1.9.0)

### Added

- Added bindings for `git_repository_commondir`
  [#1079](https://github.com/rust-lang/git2-rs/pull/1079)
- Added bindings for `git_merge_base_octopus`
  [#1088](https://github.com/rust-lang/git2-rs/pull/1088)

### Changed

- ❗ Updated to libgit2 [1.9.0](https://github.com/libgit2/libgit2/releases/tag/v1.9.0)
  [#1111](https://github.com/rust-lang/git2-rs/pull/1111)
- ❗ Removed the `ssh_key_from_memory` Cargo feature, it was unused.
  [#1087](https://github.com/rust-lang/git2-rs/pull/1087)

## 0.17.0+1.8.1 - 2024-06-13
[0.16.2...0.17.0](https://github.com/rust-lang/git2-rs/compare/libgit2-sys-0.16.2+1.7.2...libgit2-sys-0.17.0+1.8.1)

### Changed

- ❗ Updated to libgit2 [1.8.1](https://github.com/libgit2/libgit2/releases/tag/v1.8.1)
  [#1032](https://github.com/rust-lang/git2-rs/pull/1032)

## 0.16.2+1.7.2 - 2024-02-06
[0.16.1...0.16.2](https://github.com/rust-lang/git2-rs/compare/libgit2-sys-0.16.1+1.7.1...libgit2-sys-0.16.2+1.7.2)

### Added

- Added binding for `git_commit_lookup_prefix`.
  [#1011](https://github.com/rust-lang/git2-rs/pull/1011)
- Added binding for `git_object_lookup_prefix`.
  [#1014](https://github.com/rust-lang/git2-rs/pull/1014)

### Changed

- ❗ Updated to libgit2 [1.7.2](https://github.com/libgit2/libgit2/releases/tag/v1.7.2).
  This fixes [CVE-2024-24575](https://github.com/libgit2/libgit2/security/advisories/GHSA-54mf-x2rh-hq9v) and [CVE-2024-24577](https://github.com/libgit2/libgit2/security/advisories/GHSA-j2v7-4f6v-gpg8).
  [#1017](https://github.com/rust-lang/git2-rs/pull/1017)

## 0.16.1+1.7.1 - 2023-08-28
[0.16.0...0.16.1](https://github.com/rust-lang/git2-rs/compare/libgit2-sys-0.16.0+1.7.1...libgit2-sys-0.16.1+1.7.1)

### Fixed

- Fixed publish of 0.16.0 missing the libgit2 submodule.

## 0.16.0+1.7.1 - 2023-08-28
[0.15.2...0.16.0](https://github.com/rust-lang/git2-rs/compare/libgit2-sys-0.15.2+1.6.4...libgit2-sys-0.16.0+1.7.1)

### Added

- Added LIBGIT2_NO_VENDOR environment variable to force using the system libgit2.
  [#966](https://github.com/rust-lang/git2-rs/pull/966)
- Added binding for `git_blame_buffer`.
  [#981](https://github.com/rust-lang/git2-rs/pull/981)

### Changed

- Updated to libgit2 [1.7.0](https://github.com/libgit2/libgit2/releases/tag/v1.7.0).
  [#968](https://github.com/rust-lang/git2-rs/pull/968)
- Updated to libgit2 [1.7.1](https://github.com/libgit2/libgit2/releases/tag/v1.7.1).
  [#982](https://github.com/rust-lang/git2-rs/pull/982)

### Fixed

- Fixed builds with cargo's `-Zminimal-versions`.
  [#960](https://github.com/rust-lang/git2-rs/pull/960)


## 0.15.2+1.6.4 - 2023-05-27
[0.15.1...0.15.2](https://github.com/rust-lang/git2-rs/compare/libgit2-sys-0.15.1+1.6.4...libgit2-sys-0.15.2+1.6.4)

### Added

- Added bindings for stash options.
  [#930](https://github.com/rust-lang/git2-rs/pull/930)

## 0.15.1+1.6.4 - 2023-04-13
[0.15.0...0.15.1](https://github.com/rust-lang/git2-rs/compare/libgit2-sys-0.15.0+1.6.3...libgit2-sys-0.15.1+1.6.4)

### Changed

- Updated to libgit2 [1.6.4](https://github.com/libgit2/libgit2/releases/tag/v1.6.4).
  This brings in a minor fix on Windows when the ProgramData directory does not exist.
  [#948](https://github.com/rust-lang/git2-rs/pull/948)

## 0.15.0+1.6.3 - 2023-04-02
[0.14.2...0.15.0](https://github.com/rust-lang/git2-rs/compare/libgit2-sys-0.14.2+1.5.1...libgit2-sys-0.15.0+1.6.3)

### Added

- Added bindings for `git_remote_name_is_valid`, `git_reference_name_is_valid`, and `git_tag_name_is_valid`.
  [#882](https://github.com/rust-lang/git2-rs/pull/882)
- Added bindings for `git_indexer` support.
  [#911](https://github.com/rust-lang/git2-rs/pull/911)
- Added bindings for `git_index_find_prefix`.
  [#903](https://github.com/rust-lang/git2-rs/pull/903)
- Added support for the deprecated group-writeable blob file mode.
  [#887](https://github.com/rust-lang/git2-rs/pull/887)

### Changed

- Updated libssh2-sys from 0.2 to 0.3.
  This brings in numerous changes, including SHA2 algorithm support with RSA.
  [#919](https://github.com/rust-lang/git2-rs/pull/919)
- Updated to libgit2 [1.6.3](https://github.com/libgit2/libgit2/blob/main/docs/changelog.md#v163).
  This brings in many changes, including better SSH host key support on Windows and better SSH host key algorithm negotiation.
  1.6.3 is now the minimum supported version.
  [#935](https://github.com/rust-lang/git2-rs/pull/935)
- The `GIT_DIFF_` constants have been changed to be a `git_diff_option_t` type.
  [#935](https://github.com/rust-lang/git2-rs/pull/935)

### Fixed

- Fixed the rerun-if-changed build script support on Windows. This is only relevant for those working within the git2-rs source tree.
  [#916](https://github.com/rust-lang/git2-rs/pull/916)

## 0.14.2+1.5.1 - 2023-01-20
[0.14.1...0.14.2](https://github.com/rust-lang/git2-rs/compare/libgit2-sys-0.14.1+1.5.0...libgit2-sys-0.14.2+1.5.1)

### Changed
- Updated the bundled libgit2 to [1.5.1](https://github.com/libgit2/libgit2/releases/tag/v1.5.1).
  [a233483a3952d6112653be86fb5ce65267e3d5ac](https://github.com/rust-lang/git2-rs/commit/a233483a3952d6112653be86fb5ce65267e3d5ac)
  - Changes: [fbea439d4b6fc91c6b619d01b85ab3b7746e4c19...42e5db98b963ae503229c63e44e06e439df50e56](https://github.com/libgit2/libgit2/compare/fbea439d4b6fc91c6b619d01b85ab3b7746e4c19...42e5db98b963ae503229c63e44e06e439df50e56):
  - Fixes [GHSA-8643-3wh5-rmjq](https://github.com/libgit2/libgit2/security/advisories/GHSA-8643-3wh5-rmjq) to validate SSH host keys.
  - The supported libgit2 system library range is 1.5.1 to less than 1.6.0 or 1.4.5 to less than 1.5.0, which should include this fix.

## 0.13.5+1.4.5 - 2023-01-20
[0.13.4...0.13.5](https://github.com/rust-lang/git2-rs/compare/libgit2-sys-0.13.4+1.4.2...libgit2-sys-0.13.5+1.4.5)

### Changed
- Updated the bundled libgit2 to [1.4.5](https://github.com/libgit2/libgit2/releases/tag/v1.4.5).
  - Changes: [2a0d0bd19b5d13e2ab7f3780e094404828cbb9a7...cd6f679af401eda1f172402006ef8265f8bd58ea](https://github.com/libgit2/libgit2/compare/2a0d0bd19b5d13e2ab7f3780e094404828cbb9a7...cd6f679af401eda1f172402006ef8265f8bd58ea):
  - Fixes [GHSA-8643-3wh5-rmjq](https://github.com/libgit2/libgit2/security/advisories/GHSA-8643-3wh5-rmjq) to validate SSH host keys.
  - The supported libgit2 system library range is 1.4.5 to less than 1.5.0.

## 0.14.1+1.5.0 - 2023-01-10
[0.14.0...0.14.1](https://github.com/rust-lang/git2-rs/compare/libgit2-sys-0.14.0+1.5.0...libgit2-sys-0.14.1+1.5.0)

### Added
- Added variants to `git_cert_ssh_raw_type_t`.
  [#909](https://github.com/rust-lang/git2-rs/pull/909)

## 0.14.0+1.5.0 - 2022-07-28
[0.13.4...0.14.0](https://github.com/rust-lang/git2-rs/compare/libgit2-sys-0.13.4+1.4.2...libgit2-sys-0.14.0+1.5.0)

### Added
- Added bindings for ownership validation.
  [#839](https://github.com/rust-lang/git2-rs/pull/839)

### Changed

- Updated the bundled libgit2 to [1.5.0](https://github.com/libgit2/libgit2/releases/tag/v1.5.0).
  [#839](https://github.com/rust-lang/git2-rs/pull/839)
  [#858](https://github.com/rust-lang/git2-rs/pull/858)
  - Changes: [2a0d0bd19b5d13e2ab7f3780e094404828cbb9a7...fbea439d4b6fc91c6b619d01b85ab3b7746e4c19](https://github.com/libgit2/libgit2/compare/2a0d0bd19b5d13e2ab7f3780e094404828cbb9a7...fbea439d4b6fc91c6b619d01b85ab3b7746e4c19):
  - The supported libgit2 system library range is 1.4.4 to less than 1.6.0.
  - Fixes [CVE 2022-24765](https://github.com/libgit2/libgit2/releases/tag/v1.4.3).

## 0.13.4+1.4.2 - 2022-05-10
[0.13.3...0.13.4](https://github.com/rust-lang/git2-rs/compare/libgit2-sys-0.13.3+1.4.2...libgit2-sys-0.13.4+1.4.2)

### Added
- Added bindings for `git_commit_body`
  [#835](https://github.com/rust-lang/git2-rs/pull/835)

## 0.13.3+1.4.2 - 2022-04-27
[0.13.2...0.13.3](https://github.com/rust-lang/git2-rs/compare/libgit2-sys-0.13.2+1.4.2...libgit2-sys-0.13.3+1.4.2)

### Changed
- Updated the bundled libgit2 to 1.5.0-alpha.
  [#822](https://github.com/rust-lang/git2-rs/pull/822)
  - Changes: [182d0d1ee933de46bf0b5a6ec269bafa77aba9a2...2a0d0bd19b5d13e2ab7f3780e094404828cbb9a7](https://github.com/libgit2/libgit2/compare/182d0d1ee933de46bf0b5a6ec269bafa77aba9a2...2a0d0bd19b5d13e2ab7f3780e094404828cbb9a7)
- Changed the pkg-config probe to restrict linking against a version of a system-installed libgit2 to a version less than 1.5.0.
  Previously it would allow any version above 1.4.0 which could pick up an API-breaking version.
  [#817](https://github.com/rust-lang/git2-rs/pull/817)
- When using pkg-config to locate libgit2, the system lib dirs are no longer added to the search path.
  [#831](https://github.com/rust-lang/git2-rs/pull/831)
- When using the `zlib-ng-compat` Cargo feature, `libssh2-sys` is no longer automatically included unless you also enable the `ssh` feature.
  [#833](https://github.com/rust-lang/git2-rs/pull/833)

## 0.13.2+1.4.2 - 2022-03-10
[0.13.1...0.13.2](https://github.com/rust-lang/git2-rs/compare/libgit2-sys-0.13.1+1.4.2...libgit2-sys-0.13.2+1.4.2)

### Added
- Added bindings for `git_odb_exists_ext`.
  [#818](https://github.com/rust-lang/git2-rs/pull/818)

## 0.13.1+1.4.2 - 2022-02-28
[0.13.0...0.13.1](https://github.com/rust-lang/git2-rs/compare/libgit2-sys-0.13.0+1.4.1...libgit2-sys-0.13.1+1.4.2)

### Changed
- Updated the bundled libgit2 to [1.4.2](https://github.com/libgit2/libgit2/releases/tag/v1.4.2).
  [#815](https://github.com/rust-lang/git2-rs/pull/815)
  - Changes: [fdd15bcfca6b2ec4b7ecad1aa11a396cb15bd064...182d0d1ee933de46bf0b5a6ec269bafa77aba9a2](https://github.com/libgit2/libgit2/compare/fdd15bcfca6b2ec4b7ecad1aa11a396cb15bd064...182d0d1ee933de46bf0b5a6ec269bafa77aba9a2).

## 0.13.0+1.4.1 - 2022-02-24
[0.12.26...0.13.0](https://github.com/rust-lang/git2-rs/compare/libgit2-sys-0.12.26+1.3.0...libgit2-sys-0.13.0+1.4.1)

### Changed
- Changed libgit2-sys to use the presence of the `src` directory instead of `.git` to determine if it has a git submodule that needs updating.
  [#801](https://github.com/rust-lang/git2-rs/pull/801)
- Updated the bundled libgit2 to [1.4.1](https://github.com/libgit2/libgit2/releases/tag/v1.4.1) (see also [1.4.0](https://github.com/libgit2/libgit2/releases/tag/v1.4.0))
  [#806](https://github.com/rust-lang/git2-rs/pull/806)
  [#811](https://github.com/rust-lang/git2-rs/pull/811)
  - Changes: [b7bad55e4bb0a285b073ba5e02b01d3f522fc95d...fdd15bcfca6b2ec4b7ecad1aa11a396cb15bd064](https://github.com/libgit2/libgit2/compare/b7bad55e4bb0a285b073ba5e02b01d3f522fc95d...fdd15bcfca6b2ec4b7ecad1aa11a396cb15bd064)
  - The supported libgit2 system library range is 1.4.0 or greater.
