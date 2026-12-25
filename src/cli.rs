//! Command line parsing.

use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};

/// Each file gets its own window, so guard against a stray `mdv *`.
const MAX_FILES: usize = 10;

pub const HELP: &str = "mdv — Native Markdown Focus Viewer

Usage: mdv [OPTIONS] [FILE]...

Arguments:
  [FILE]...     Markdown files to view (relative, absolute, or ~/path), each in its own window

Options:
  -h, --help    Print this help information and exit
  -v, --version Print version information and exit
  --            Treat everything after this as a file name

Examples:
  mdv README.md
  mdv ~/notes/meeting.md
  mdv /var/log/report.md";

#[derive(Debug, PartialEq)]
pub enum Command {
    Help,
    Version,
    Open(Vec<PathBuf>),
}

/// Parses the arguments after the program name.
pub fn parse(args: impl IntoIterator<Item = OsString>) -> Result<Command, String> {
    let mut files = Vec::new();
    let mut only_files = false;
    for arg in args {
        let option = arg.to_string_lossy();
        if only_files || !option.starts_with('-') {
            files.push(resolve_path(&arg));
            continue;
        }
        match option.as_ref() {
            "--" => only_files = true,
            "-h" | "--help" => return Ok(Command::Help),
            "-v" | "--version" => return Ok(Command::Version),
            unknown => {
                return Err(format!(
                    "unknown option '{unknown}' (use '--' before a file name that starts with '-')"
                ));
            }
        }
    }
    if files.len() > MAX_FILES {
        return Err(format!(
            "{} files given, but at most {MAX_FILES} can be opened at once",
            files.len()
        ));
    }
    Ok(Command::Open(files))
}

fn resolve_path(arg: &OsStr) -> PathBuf {
    // Names that are not valid UTF-8 can only be plain paths.
    let Some(arg) = arg.to_str() else {
        return PathBuf::from(arg);
    };
    // A name that exists is taken as it is, whatever is in it.
    if Path::new(arg).exists() {
        return PathBuf::from(arg);
    }
    let clean = arg.trim();

    // Strip "file://" URI scheme and decode percent-encoded URLs (common when launched via file managers)
    let path_str = if let Some(stripped) = clean.strip_prefix("file://") {
        urlencoding::decode(stripped)
            .map(|c| c.into_owned())
            .unwrap_or_else(|_| stripped.to_string())
    } else {
        clean.to_string()
    };

    if let Some(stripped) = path_str.strip_prefix("~/") {
        if let Ok(home) = std::env::var("HOME") {
            return PathBuf::from(home).join(stripped);
        }
    } else if path_str == "~"
        && let Ok(home) = std::env::var("HOME")
    {
        return PathBuf::from(home);
    }
    PathBuf::from(path_str)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse_strs(args: &[&str]) -> Result<Command, String> {
        parse(args.iter().map(OsString::from))
    }

    fn resolve(arg: &str) -> PathBuf {
        resolve_path(OsStr::new(arg))
    }

    #[test]
    fn test_parse_files_and_options() {
        let open = |files: &[&str]| Ok(Command::Open(files.iter().map(PathBuf::from).collect()));
        assert_eq!(parse_strs(&[]), open(&[]));
        assert_eq!(parse_strs(&["a.md", "b.md"]), open(&["a.md", "b.md"]));
        assert_eq!(parse_strs(&["--", "-x.md"]), open(&["-x.md"]));
        assert_eq!(parse_strs(&["a.md", "--help"]), Ok(Command::Help));
        assert_eq!(parse_strs(&["-v"]), Ok(Command::Version));
        assert!(parse_strs(&["--nope"]).unwrap_err().contains("--nope"));
        assert!(parse_strs(&["a.md"; 11]).is_err());
    }

    #[test]
    fn test_parse_non_utf8_file_name() {
        use std::os::unix::ffi::OsStringExt;
        let name = OsString::from_vec(b"caf\xe9.md".to_vec());
        assert_eq!(
            parse([name.clone()]),
            Ok(Command::Open(vec![PathBuf::from(name)]))
        );
    }

    #[test]
    fn test_resolve_path_standard() {
        assert_eq!(resolve("sample.md"), PathBuf::from("sample.md"));
        assert_eq!(resolve("/tmp/test.md"), PathBuf::from("/tmp/test.md"));
    }

    #[test]
    fn test_resolve_path_file_uri() {
        assert_eq!(
            resolve("file:///tmp/test.md"),
            PathBuf::from("/tmp/test.md")
        );
        assert_eq!(
            resolve("file:///tmp/my%20meeting%20notes.md"),
            PathBuf::from("/tmp/my meeting notes.md")
        );
    }

    #[test]
    fn test_resolve_path_keeps_spaces_of_existing_files() {
        let name = format!(" mdv-test-{} .md", std::process::id());
        let path = std::env::temp_dir().join(&name);
        let end = path.with_file_name(format!("{name} "));
        std::fs::write(&end, "").unwrap();
        assert_eq!(resolve(end.to_str().unwrap()), end);
        std::fs::remove_file(&end).unwrap();
        assert_eq!(resolve(" a.md "), PathBuf::from("a.md"));
    }

    #[test]
    fn test_resolve_path_home_expansion() {
        if let Ok(home) = std::env::var("HOME") {
            assert_eq!(
                resolve("~/docs/notes.md"),
                PathBuf::from(home).join("docs/notes.md")
            );
        }
    }
}
