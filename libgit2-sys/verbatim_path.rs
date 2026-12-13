// Used by `build.rs`, and by the crate's unit tests so it can be tested.

use std::path::PathBuf;

/// Removes the `\\?\` prefix from a verbatim Windows path to a plain drive
/// path, such as `\\?\C:\foo`.
///
/// Cargo passes verbatim paths in `OUT_DIR` and `DEP_*_INCLUDE` when it is
/// invoked with one, for example `cargo build --manifest-path \\?\C:\...`.
/// C compilers such as `cl.exe` can't find headers through a verbatim include
/// directory, so they fail with "Cannot open include file".
///
/// Other verbatim paths, like `\\?\UNC\server\share`, and paths that would
/// mean something else without the prefix are returned unchanged.
pub fn strip_verbatim_prefix(path: PathBuf) -> PathBuf {
    let Some(rest) = path.to_str().and_then(|s| s.strip_prefix(r"\\?\")) else {
        return path;
    };
    let bytes = rest.as_bytes();
    let is_drive_path =
        bytes.len() >= 3 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':' && bytes[2] == b'\\';
    // `.` and `..` are literal in a verbatim path but not in a normal one. A `/`
    // can't be part of a file name, so it's kept and read as a separator.
    let is_literal = rest.split(['\\', '/']).any(|c| c == "." || c == "..");
    if is_drive_path && !is_literal {
        PathBuf::from(rest)
    } else {
        path
    }
}

#[cfg(test)]
mod tests {
    use super::strip_verbatim_prefix;
    use std::path::PathBuf;

    fn strip(path: &str) -> PathBuf {
        strip_verbatim_prefix(PathBuf::from(path))
    }

    #[test]
    fn strips_drive_path() {
        assert_eq!(
            strip(r"\\?\C:\proj\target\debug\build\libgit2-sys-1\out"),
            PathBuf::from(r"C:\proj\target\debug\build\libgit2-sys-1\out")
        );
        assert_eq!(strip(r"\\?\d:\out"), PathBuf::from(r"d:\out"));
        // As built by some `-sys` crates for `DEP_*_INCLUDE`.
        assert_eq!(
            strip(r"\\?\C:\proj\target\debug\build\libz-sys-1\out/include"),
            PathBuf::from(r"C:\proj\target\debug\build\libz-sys-1\out/include")
        );
    }

    #[test]
    fn keeps_other_paths() {
        for path in [
            r"\\?\UNC\server\share\out",
            r"\\?\Volume{0a1b2c3d-0000-0000-0000-000000000000}\out",
            r"\\?\C:",
            r"\\?\C:\out\..\include",
            r"\\?\C:\out/../include",
            r"\\?\C:\out\.\include",
            r"C:\proj\target\out",
            "/home/user/target/out",
        ] {
            assert_eq!(strip(path), PathBuf::from(path), "{path}");
        }
    }
}
