use std::env;
use std::path::PathBuf;

fn main() {
    let mut cfg = ctest2::TestGenerator::new();
    if let Some(root) = env::var_os("DEP_GIT2_ROOT") {
        cfg.include(PathBuf::from(root).join("include"));
        // The vendored libgit2 is built with `GIT_STATIC`,
        // so declare its API the same way instead of as `dllimport`.
        if env::var("CARGO_CFG_WINDOWS").is_ok() {
            cfg.define("GIT_STATIC", None);
        }
    }

    cfg.header("git2.h")
        .header("git2/sys/errors.h")
        .header("git2/sys/transport.h")
        .header("git2/sys/remote.h")
        .header("git2/sys/refs.h")
        .header("git2/sys/refdb_backend.h")
        .header("git2/sys/odb_backend.h")
        .header("git2/sys/mempack.h")
        .header("git2/sys/repository.h")
        .header("git2/sys/cred.h")
        .header("git2/sys/email.h")
        .header("git2/sys/config.h")
        .header("git2/cred_helpers.h")
        .type_name(|s, _, _| match s {
            "git_refdb_mode_t" => "mode_t".to_string(),
            _ => s.to_string(),
        });
    cfg.field_name(|_, f| match f {
        "kind" => "type".to_string(),
        _ => f.to_string(),
    });
    cfg.skip_field(|struct_, f| {
        // the real name of this field is ref but that is a reserved keyword
        struct_ == "git_worktree_add_options" && f == "reference"
    });
    cfg.skip_struct(|struct_| {
        // This type has a `const git_oid id` field which causes problems with
        // ctest, and starting in clang 21, the
        // default-const-init-field-unsafe lint is now a warning (which is
        // then denied). This probably needs to be fixed in ctest.
        // Alternatively, we could detect the usage of clang and add a
        // compiler flag to disable that warning.
        struct_ == "git_rebase_operation"
    });
    cfg.skip_signededness(|s| match s {
        s if s.ends_with("_cb") => true,
        s if s.ends_with("_callback") => true,
        "git_push_transfer_progress" | "git_push_negotiation" | "git_packbuilder_progress" => true,
        _ => false,
    });

    // `git2/sys/refdb_backend.h` uses `mode_t`, which MSVC lacks.
    // libgit2 typedefs it internally in `msvc-compat.h`, not in a public header.
    if env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc") {
        cfg.define("mode_t", Some("unsigned short"));
    }

    // GIT_FILEMODE_BLOB_GROUP_WRITABLE is not a public const in libgit2
    cfg.define("GIT_FILEMODE_BLOB_GROUP_WRITABLE", Some("0100664"));

    cfg.skip_const(|c| {
        // libgit2 2.0.0 defines this as the undefined `GIT_STATUS_NO_REFRESH`.
        // TODO: remove with the constant in libgit2-sys 0.20.0 (git2 0.23.0).
        c == "GIT_STATUS_OPT_NO_REFRESH"
    });

    // not entirely sure why this is failing...
    cfg.skip_roundtrip(|t| {
        t == "git_clone_options"
            || t == "git_submodule_update_options"
            // ctest2 sees differing padding bytes through this deprecated typedef alias.
            || t == "git_cred"
    });

    cfg.skip_type(|t| {
        t == "__enum_ty"
            // An alias of the opaque `git_status`.
            // ctest checks the size of every alias but never of an opaque type,
            // so skipping it loses no coverage.
            // TODO: remove with the alias in libgit2-sys 0.20.0 (git2 0.23.0).
            || t == "git_status_list"
    });
    cfg.generate("../libgit2-sys/lib.rs", "all.rs");
}
