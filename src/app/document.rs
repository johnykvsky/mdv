//! Loading documents, navigation history and link handling.

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{TryRecvError, channel};

use super::{FileData, HistoryEntry, MdvApp, preview_id};
use crate::watcher::{Change, FileUpdate, FileWatcher};

/// Extensions of files that mdv shows itself.
const MD_EXTENSIONS: &[&str] = &["md", "markdown", "mdown", "mkdn", "txt"];

impl MdvApp {
    /// Loads a document from disk. On error the current document is left untouched.
    pub fn load_file(&mut self, path: &Path, ctx: &egui::Context) -> Result<(), String> {
        let canonical = path.canonicalize().unwrap_or_else(|_| path.to_path_buf());
        if !canonical.is_file() {
            return Err(format!("File not found: {}", canonical.display()));
        }

        let content = crate::text::read(&canonical)?;

        let filename = canonical
            .file_name()
            .map_or_else(|| "document.md".into(), |f| f.to_string_lossy())
            .into_owned();

        self.show_document(
            FileData {
                path: Some(canonical),
                filename,
                content,
            },
            ctx,
        );
        Ok(())
    }

    /// Makes `file` the open document, scrolled to the top.
    fn show_document(&mut self, file: FileData, ctx: &egui::Context) {
        self.search_state.reset(&mut self.commonmark_cache);

        self.current_scroll_offset = 0.0;
        self.pending_scroll_offset = Some(0.0);
        self.current_scroll_ratio = 0.0;
        self.pending_scroll_ratio = None;

        self.file_gone = file.path.as_ref().is_some_and(|path| !path.exists());
        // Attach live file watcher
        self.watcher = file.path.as_ref().and_then(|path| {
            FileWatcher::watch(path, self.file_tx.clone(), ctx.clone())
                .inspect_err(|e| eprintln!("Warning: Failed to attach file watcher: {e}"))
                .ok()
        });

        ctx.send_viewport_cmd(egui::ViewportCommand::Title(format!(
            "{} - mdv v{}",
            file.filename,
            env!("CARGO_PKG_VERSION")
        )));
        self.current_file = Some(file);
    }

    /// Loads the file given on the command line, showing an error page if that fails.
    pub(super) fn open_initial_file(&mut self, path: &Path, ctx: &egui::Context) {
        if let Err(error) = self.load_file(path, ctx) {
            self.show_document(
                FileData {
                    path: None,
                    filename: "Cannot Open File".to_string(),
                    content: format!("# Cannot Open File\n\n```text\n{error}\n```\n"),
                },
                ctx,
            );
        }
    }

    /// Opens another document and records the current one in history.
    /// If loading fails, stays on the current document and shows why.
    pub(super) fn navigate_to(&mut self, path: &Path, ctx: &egui::Context) -> bool {
        let previous = self.history_entry();
        if let Err(error) = self.load_file(path, ctx) {
            self.set_toast(error);
            return false;
        }
        if let Some(entry) = previous {
            self.add_to_history(entry);
        }
        true
    }

    /// Replaces the open document's content after it changed on disk.
    pub(super) fn apply_file_update(&mut self, update: FileUpdate) {
        let Some(file) = self.current_file.as_mut() else {
            return;
        };
        // A late event from a previously open file must not overwrite this one.
        if file.path.as_ref() != Some(&update.path) {
            return;
        }
        let content = match update.change {
            Change::Content(content) => content,
            Change::Gone => {
                self.file_gone = true;
                let toast = format!("{} was deleted or renamed", file.filename);
                return self.set_toast(toast);
            }
        };
        self.file_gone = false;
        // Saving without changes, or changing only metadata, also sends events.
        if file.content == content {
            return;
        }
        file.content = content;
        self.refresh_search();
        self.set_toast("Updated from disk");
    }

    fn history_entry(&self) -> Option<HistoryEntry> {
        self.current_file.as_ref().map(|current| HistoryEntry {
            path: current.path.clone(),
            filename: current.filename.clone(),
            content: current.content.clone(),
            scroll_ratio: self.current_scroll_ratio,
        })
    }

    fn add_to_history(&mut self, entry: HistoryEntry) {
        self.history.push(entry);
        if self.history.len() > 50 {
            self.history.remove(0);
        }
    }

    #[cfg(test)]
    pub(super) fn push_history(&mut self) {
        if let Some(entry) = self.history_entry() {
            self.add_to_history(entry);
        }
    }

    pub fn go_back(&mut self, ctx: &egui::Context) -> bool {
        let Some(prev) = self.history.pop() else {
            self.set_toast("No previous document in history");
            return false;
        };
        let reloaded = match &prev.path {
            Some(path) => self.load_file(path, ctx),
            None => Err(String::new()),
        };
        let toast = match reloaded {
            Ok(()) => format!("Returned to {}", prev.filename),
            // The file is gone or unreadable: show it as it was. If it comes
            // back, the watcher updates it.
            Err(_) => {
                let toast = if prev.path.is_some() {
                    format!("{} can't be read, showing the last version", prev.filename)
                } else {
                    format!("Returned to {}", prev.filename)
                };
                self.show_document(
                    FileData {
                        path: prev.path,
                        filename: prev.filename,
                        content: prev.content,
                    },
                    ctx,
                );
                toast
            }
        };
        self.pending_scroll_ratio = Some(prev.scroll_ratio);
        self.pending_scroll_offset = None;
        self.set_toast(toast);
        true
    }

    pub fn open_file_dialog(&mut self, ctx: &egui::Context) {
        if self.picker.is_some() {
            return;
        }
        let dialog = rfd::FileDialog::new().add_filter("Markdown / Text", MD_EXTENSIONS);
        let (sender, picker) = channel();
        self.picker = Some(picker);
        let ctx = ctx.clone();
        let show = move || {
            let _ = sender.send(dialog.pick_file());
            ctx.request_repaint();
        };
        std::thread::spawn(show);
    }

    /// Takes what threads have finished: the file chooser, and opening other programs.
    pub(super) fn handle_threads(&mut self, ctx: &egui::Context) {
        let picked = match self.picker.as_ref().map(|picker| picker.try_recv()) {
            Some(Ok(picked)) => picked,
            Some(Err(TryRecvError::Disconnected)) => None,
            Some(Err(TryRecvError::Empty)) | None => return self.show_problems(),
        };
        self.picker = None;
        if let Some(path) = picked
            && self.navigate_to(&path, ctx)
            && let Some(ref file) = self.current_file
        {
            self.set_toast(format!("Loaded {}", file.filename));
        }
        self.show_problems();
    }

    fn show_problems(&mut self) {
        while let Ok(problem) = self.problem_rx.try_recv() {
            self.set_toast(problem);
        }
    }

    /// Hands a link or file to another program, which can take a while.
    fn open_outside(&mut self, target: OsString, toast: &str, ctx: &egui::Context) {
        self.set_toast(toast);
        let (opener, problems, ctx) = (self.opener, self.problem_tx.clone(), ctx.clone());
        std::thread::spawn(move || {
            if let Err(e) = opener(&target) {
                let _ = problems.send(format!("Failed to open {}: {e}", target.display()));
                ctx.request_repaint();
            }
        });
    }

    /// Opens the first Markdown file among those dropped on the window.
    pub(super) fn handle_dropped_files(&mut self, ctx: &egui::Context) {
        let dropped = ctx.input(|i| i.raw.dropped_files.clone());
        if dropped.is_empty() {
            return;
        }
        let Some(file) = dropped.iter().find(|file| is_markdown(file.path())) else {
            self.set_toast("Only Markdown and text files can be opened");
            return;
        };
        if self.navigate_to(file.path(), ctx)
            && let Some(ref file) = self.current_file
        {
            self.set_toast(format!("Opened {}", file.filename));
        }
    }

    pub fn handle_link_click(&mut self, link: &str, ctx: &egui::Context) {
        let trimmed = link.trim();
        if trimmed.is_empty() {
            return;
        }

        // 1. In-document anchor link
        if trimmed.starts_with('#') {
            if let Some(target) = trimmed.strip_prefix('#') {
                let decoded = urlencoding::decode(target)
                    .map(|c| c.into_owned())
                    .unwrap_or_else(|_| target.to_string());
                self.commonmark_cache
                    .scroll_to_heading(&preview_id(), Some(decoded));
                ctx.request_repaint();
            }
            return;
        }

        // 2. Web link
        let scheme = scheme(trimmed);
        if let Some("http" | "https" | "mailto" | "tel" | "ftp" | "ftps") = scheme.as_deref() {
            self.open_outside(trimmed.into(), "Opening link…", ctx);
            return;
        }

        // 3. Local filesystem links
        let without_file_scheme = if scheme.as_deref() == Some("file") {
            let path = &trimmed["file:".len()..];
            path.strip_prefix("//").unwrap_or(path)
        } else {
            trimmed
        };
        let anchor_opt = without_file_scheme
            .find('#')
            .map(|idx| &without_file_scheme[idx + 1..]);
        let clean_path = if let Some(idx) = without_file_scheme.find('#') {
            &without_file_scheme[..idx]
        } else {
            without_file_scheme
        };

        if clean_path.is_empty() {
            return;
        }

        let decoded = urlencoding::decode(clean_path)
            .map(|c| c.into_owned())
            .unwrap_or_else(|_| clean_path.to_string());

        let base_dir = self
            .current_file
            .as_ref()
            .and_then(|f| f.path.as_ref())
            .and_then(|p| p.parent().map(|p| p.to_path_buf()))
            .unwrap_or_else(|| std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")));

        let target_path = if decoded.starts_with('/') || decoded.starts_with('~') {
            resolve_path(&decoded)
        } else {
            base_dir.join(&decoded)
        };

        let canonical = match target_path.canonicalize() {
            Ok(c) => c,
            Err(_) => {
                self.set_toast(match scheme.as_deref() {
                    None | Some("file") => {
                        format!("File does not exist: {}", target_path.display())
                    }
                    Some(scheme) => format!("mdv does not open {scheme}: links"),
                });
                return;
            }
        };

        if canonical.is_dir() {
            self.open_outside(canonical.into(), "Opening folder…", ctx);
            return;
        }
        if !canonical.is_file() {
            self.set_toast(format!("Target is not a file: {}", canonical.display()));
            return;
        }

        let ext = canonical
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| e.to_lowercase())
            .unwrap_or_default();

        // Markdown files -> open in mdv
        if MD_EXTENSIONS.contains(&ext.as_str()) {
            if self.navigate_to(&canonical, ctx) {
                if let Some(anchor) = anchor_opt {
                    let decoded_anchor = urlencoding::decode(anchor)
                        .map(|c| c.into_owned())
                        .unwrap_or_else(|_| anchor.to_string());
                    self.commonmark_cache
                        .scroll_to_heading(&preview_id(), Some(decoded_anchor));
                }
                if let Some(ref file) = self.current_file {
                    self.set_toast(format!("Opened {}", file.filename));
                }
            }
        } else {
            // Other files -> open in system default app
            match external_file_policy(&ext) {
                ExternalFile::Safe => self.open_externally(&canonical, ctx),
                ExternalFile::Ask => {
                    self.pending_external = Some(canonical);
                    self.focus_open_button = true;
                }
                ExternalFile::Blocked => self.set_toast(format!(
                    "Blocked for security: Opening .{ext} file is not allowed"
                )),
            }
        }
    }

    pub(super) fn open_externally(&mut self, path: &Path, ctx: &egui::Context) {
        self.open_outside(path.into(), "Opening in system application…", ctx);
    }
}

/// The lowercase scheme of a link, such as `https`. A single letter is none.
fn scheme(link: &str) -> Option<String> {
    let (scheme, _) = link.split_once(':')?;
    let valid = scheme.len() > 1
        && scheme.starts_with(|c: char| c.is_ascii_alphabetic())
        && scheme
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "+-.".contains(c));
    valid.then(|| scheme.to_ascii_lowercase())
}

/// Whether mdv shows this file itself, judging by its extension.
pub(super) fn is_markdown(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| MD_EXTENSIONS.contains(&e.to_lowercase().as_str()))
}

#[derive(Debug, PartialEq)]
pub(super) enum ExternalFile {
    /// Documents and media.
    Safe,
    /// Might run code, depending on the system's default application.
    Ask,
    /// Runs code when opened.
    Blocked,
}

/// Decides whether a linked file may be opened, by its lowercase extension.
pub(super) fn external_file_policy(ext: &str) -> ExternalFile {
    const SAFE: &[&str] = &[
        "png", "jpg", "jpeg", "gif", "webp", "bmp", "ico", "tif", "tiff", "avif", "heic", "pdf",
        "epub", "docx", "xlsx", "pptx", "odt", "ods", "odp", "csv", "tsv", "log", "mp3", "wav",
        "ogg", "flac", "m4a", "mp4", "webm", "mkv", "mov", "avi",
    ];
    const BLOCKED: &[&str] = &[
        "sh", "bash", "zsh", "bin", "run", "appimage", "desktop", "exe", "bat", "cmd", "vbs",
        "ps1", "com", "msi", "command", "tool", "terminal", "jar", "lnk", "scr", "hta",
    ];
    if SAFE.contains(&ext) {
        ExternalFile::Safe
    } else if BLOCKED.contains(&ext) {
        ExternalFile::Blocked
    } else {
        ExternalFile::Ask
    }
}

fn resolve_path(arg: &str) -> PathBuf {
    if let Some(stripped) = arg.strip_prefix("~/") {
        if let Ok(home) = std::env::var("HOME") {
            return PathBuf::from(home).join(stripped);
        }
    } else if arg == "~"
        && let Ok(home) = std::env::var("HOME")
    {
        return PathBuf::from(home);
    }
    PathBuf::from(arg)
}
