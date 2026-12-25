//! Follows the open document on disk.

use notify::{Config, EventKind, RecommendedWatcher, RecursiveMode, Watcher};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::{Duration, Instant};

/// A save sends several events. It is over after this long without one.
const QUIET: Duration = Duration::from_millis(60);
/// A program that keeps writing must not hold up the updates forever.
const LONGEST_WAIT: Duration = Duration::from_secs(1);

#[derive(Debug, Clone, PartialEq)]
pub enum Change {
    Content(String),
    /// Deleted or renamed. It may come back.
    Gone,
}

#[derive(Debug, Clone)]
pub struct FileUpdate {
    pub path: PathBuf,
    pub change: Change,
}

pub struct FileWatcher {
    _watcher: RecommendedWatcher,
}

impl FileWatcher {
    /// Reports changes until it is dropped.
    pub fn watch(
        target: &Path,
        tx: Sender<FileUpdate>,
        egui_ctx: egui::Context,
    ) -> Result<Self, String> {
        let path = target
            .canonicalize()
            .unwrap_or_else(|_| target.to_path_buf());
        // Editors replace the file when they save, so its folder is watched.
        let folder = path.parent().unwrap_or(&path).to_path_buf();

        let (events, changed) = channel();
        let (file, parent) = (path.clone(), folder.clone());
        let mut watcher = RecommendedWatcher::new(
            move |result: notify::Result<notify::Event>| {
                let Ok(event) = result else { return };
                let relevant = match event.kind {
                    EventKind::Modify(_) | EventKind::Create(_) => {
                        event.paths.is_empty()
                            || event
                                .paths
                                .iter()
                                .any(|p| p.file_name() == file.file_name())
                    }
                    EventKind::Remove(_) => event
                        .paths
                        .iter()
                        .any(|p| p.file_name() == file.file_name() || *p == parent),
                    _ => false,
                };
                if relevant {
                    let _ = events.send(());
                }
            },
            Config::default(),
        )
        .map_err(|e| format!("Failed to create watcher: {e}"))?;
        watcher
            .watch(&folder, RecursiveMode::NonRecursive)
            .map_err(|e| format!("Failed to watch directory '{}': {e}", folder.display()))?;

        // Ends with the watcher, which holds the other end of the channel.
        std::thread::spawn(move || {
            while changed.recv().is_ok() {
                let Some(change) = settled(&path, &changed) else {
                    continue;
                };
                let path = path.clone();
                if tx.send(FileUpdate { path, change }).is_err() {
                    return;
                }
                egui_ctx.request_repaint();
            }
        });
        Ok(Self { _watcher: watcher })
    }
}

/// Waits until the file is written. `None` if it cannot be read.
fn settled(path: &Path, changed: &Receiver<()>) -> Option<Change> {
    let deadline = Instant::now() + LONGEST_WAIT;
    let left = || deadline.saturating_duration_since(Instant::now());
    loop {
        while !left().is_zero() && changed.recv_timeout(QUIET.min(left())).is_ok() {}

        let change = match std::fs::metadata(path) {
            Ok(_) => Change::Content(crate::text::read(path).ok()?),
            Err(_) => Change::Gone,
        };
        // Some programs delete or empty the file first, and write it a bit later.
        let finished = !matches!(&change, Change::Gone) && change != Change::Content(String::new());
        if finished || changed.recv_timeout(left()).is_err() {
            return Some(change);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write as _;

    struct Watched {
        folder: PathBuf,
        path: PathBuf,
        updates: Receiver<FileUpdate>,
        _watcher: FileWatcher,
    }

    impl Watched {
        fn new(name: &str) -> Self {
            let folder =
                std::env::temp_dir().join(format!("mdv-watch-{}-{name}", std::process::id()));
            let _ = std::fs::remove_dir_all(&folder);
            std::fs::create_dir_all(&folder).unwrap();
            let path = folder.canonicalize().unwrap().join("a.md");
            std::fs::write(&path, "old").unwrap();
            let (tx, updates) = channel();
            let watcher = FileWatcher::watch(&path, tx, egui::Context::default()).unwrap();
            Self {
                folder,
                path,
                updates,
                _watcher: watcher,
            }
        }

        fn next(&self) -> Change {
            let update = self.updates.recv_timeout(Duration::from_secs(10)).unwrap();
            assert_eq!(update.path, self.path);
            update.change
        }
    }

    impl Drop for Watched {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.folder);
        }
    }

    #[test]
    fn test_slow_save_is_reported_once_it_is_done() {
        let watched = Watched::new("slow");
        let mut file = std::fs::File::create(&watched.path).unwrap();
        std::thread::sleep(QUIET * 3);
        file.write_all(b"new").unwrap();
        assert_eq!(watched.next(), Change::Content("new".into()));
    }

    #[test]
    fn test_replaced_and_deleted_files_are_noticed() {
        let watched = Watched::new("replaced");
        let temporary = watched.folder.join("a.md.tmp");
        std::fs::write(&temporary, "new").unwrap();
        std::fs::rename(&temporary, &watched.path).unwrap();
        assert_eq!(watched.next(), Change::Content("new".into()));

        std::fs::remove_file(&watched.path).unwrap();
        assert_eq!(watched.next(), Change::Gone);
        std::fs::write(&watched.path, "back").unwrap();
        assert_eq!(watched.next(), Change::Content("back".into()));
    }

    #[test]
    fn test_emptied_file_is_reported() {
        let watched = Watched::new("emptied");
        std::fs::write(&watched.path, "").unwrap();
        assert_eq!(watched.next(), Change::Content(String::new()));
    }
}
