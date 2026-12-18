//! Loading documents, navigation history and link handling.

use std::path::{Path, PathBuf};

use super::{FileData, HistoryEntry, MdvApp, preview_id};
use crate::watcher::{FileUpdate, FileWatcher};

impl MdvApp {
    /// Loads a document from disk. On error the current document is left untouched.
    pub fn load_file(&mut self, path: &Path, ctx: &egui::Context) -> Result<(), String> {
        let canonical = path.canonicalize().unwrap_or_else(|_| path.to_path_buf());
        if !canonical.is_file() {
            return Err(format!("File not found: {}", canonical.display()));
        }

        let content = std::fs::read_to_string(&canonical)
            .map_err(|e| format!("Failed to read '{}': {}", canonical.display(), e))?;

        let filename = canonical
            .file_name()
            .and_then(|f| f.to_str())
            .unwrap_or("document.md")
            .to_string();

        self.search_state.reset(&mut self.commonmark_cache);
        self.current_file = Some(FileData {
            path: Some(canonical.clone()),
            filename: filename.clone(),
            content,
        });

        // Reset scroll position to top for newly opened file
        self.current_scroll_offset = 0.0;
        self.pending_scroll_offset = Some(0.0);
        self.current_scroll_ratio = 0.0;
        self.pending_scroll_ratio = None;

        // Attach live file watcher
        match FileWatcher::watch(&canonical, self.file_tx.clone(), ctx.clone()) {
            Ok(watcher) => {
                self.watcher = Some(watcher);
            }
            Err(e) => {
                eprintln!("Warning: Failed to attach file watcher: {}", e);
                self.watcher = None;
            }
        }

        ctx.send_viewport_cmd(egui::ViewportCommand::Title(format!(
            "{} - mdv v{}",
            filename,
            env!("CARGO_PKG_VERSION")
        )));
        Ok(())
    }

    /// Loads the file given on the command line, showing an error page if that fails.
    pub(super) fn open_initial_file(&mut self, path: &Path, ctx: &egui::Context) {
        if let Err(error) = self.load_file(path, ctx) {
            self.current_file = Some(FileData {
                path: None,
                filename: "Cannot Open File".to_string(),
                content: format!("# Cannot Open File\n\n```text\n{error}\n```\n"),
            });
            ctx.send_viewport_cmd(egui::ViewportCommand::Title(format!(
                "Cannot Open File - mdv v{}",
                env!("CARGO_PKG_VERSION")
            )));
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
        file.content = update.content;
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
        if let Some(prev) = self.history.pop() {
            if let Some(path) = prev.path {
                match self.load_file(&path, ctx) {
                    Ok(()) => {
                        self.pending_scroll_ratio = Some(prev.scroll_ratio);
                        self.pending_scroll_offset = None;
                        self.set_toast(format!("Returned to {}", prev.filename));
                        return true;
                    }
                    Err(error) => self.set_toast(error),
                }
            } else {
                self.current_file = Some(FileData {
                    path: None,
                    filename: prev.filename.clone(),
                    content: prev.content,
                });
                self.watcher = None;
                self.pending_scroll_ratio = Some(prev.scroll_ratio);
                self.pending_scroll_offset = None;
                self.set_toast(format!("Returned to {}", prev.filename));
                return true;
            }
        } else {
            self.set_toast("No previous document in history");
        }
        false
    }

    pub fn open_file_dialog(&mut self, ctx: &egui::Context) {
        let picked = rfd::FileDialog::new()
            .add_filter(
                "Markdown / Text",
                &["md", "markdown", "mdown", "mkdn", "txt"],
            )
            .pick_file();

        if let Some(path) = picked
            && self.navigate_to(&path, ctx)
            && let Some(ref file) = self.current_file
        {
            self.set_toast(format!("Loaded {}", file.filename));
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
        if trimmed.starts_with("http://")
            || trimmed.starts_with("https://")
            || trimmed.starts_with("mailto:")
        {
            if let Err(e) = open::that(trimmed) {
                self.set_toast(format!("Failed to open link: {}", e));
            } else {
                self.set_toast("Opened in browser");
            }
            return;
        }

        // 3. Local filesystem links
        let without_file_scheme = trimmed.strip_prefix("file://").unwrap_or(trimmed);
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
                self.set_toast(format!("File does not exist: {}", target_path.display()));
                return;
            }
        };

        if !canonical.is_file() {
            self.set_toast(format!("Target is not a file: {}", canonical.display()));
            return;
        }

        // Security check: Block scripts and binaries
        let ext = canonical
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| e.to_lowercase())
            .unwrap_or_default();

        const BLOCKED_EXTENSIONS: &[&str] = &[
            "sh", "bash", "zsh", "bin", "run", "appimage", "desktop", "exe", "bat", "cmd", "vbs",
            "ps1", "com", "msi",
        ];
        if BLOCKED_EXTENSIONS.contains(&ext.as_str()) {
            self.set_toast(format!(
                "Blocked for security: Opening .{ext} file is not allowed"
            ));
            return;
        }

        // Markdown files -> open in mdv
        const MD_EXTENSIONS: &[&str] = &["md", "markdown", "mdown", "mkdn", "txt"];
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
            // Other files (images, PDFs, documents) -> open in system default app
            if let Err(e) = open::that(&canonical) {
                self.set_toast(format!("Failed to open file: {}", e));
            } else {
                self.set_toast("Opened in system application");
            }
        }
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
