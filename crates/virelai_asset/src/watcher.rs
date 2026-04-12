use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::time::Instant;
use notify::{self, RecursiveMode, Watcher};

/// The type of file change detected.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChangeType {
    Created,
    Modified,
    Removed,
}

/// A debounced file change event.
#[derive(Debug, Clone)]
pub struct FileChange {
    pub path: PathBuf,
    pub change_type: ChangeType,
}

/// Watches project directories for file changes using the `notify` crate.
/// Debounces events: changes to the same file within 200ms are coalesced.
pub struct FileWatcher {
    _watcher: notify::RecommendedWatcher,
    rx: mpsc::Receiver<notify::Result<notify::Event>>,
    /// Tracks last event time per path for debouncing.
    pending: HashMap<PathBuf, (Instant, ChangeType)>,
}

/// Debounce window in milliseconds.
const DEBOUNCE_MS: u128 = 200;

impl FileWatcher {
    /// Create a new file watcher that monitors the given directories.
    /// Returns an error if the watcher fails to start (non-fatal -- the engine
    /// should log a warning and continue without hot reload).
    pub fn new(watch_dirs: &[&Path]) -> Result<Self, String> {
        let (tx, rx) = mpsc::channel();
        let mut watcher = notify::recommended_watcher(tx)
            .map_err(|e| format!("Failed to create file watcher: {e}"))?;

        for dir in watch_dirs {
            if dir.is_dir() {
                watcher.watch(dir, RecursiveMode::Recursive)
                    .map_err(|e| format!("Failed to watch {}: {e}", dir.display()))?;
            }
        }

        Ok(Self {
            _watcher: watcher,
            rx,
            pending: HashMap::new(),
        })
    }

    /// Non-blocking poll for file changes. Called once per frame.
    /// Returns debounced, coalesced changes.
    pub fn poll(&mut self) -> Vec<FileChange> {
        let now = Instant::now();

        // Drain all pending events from the channel
        while let Ok(event_result) = self.rx.try_recv() {
            if let Ok(event) = event_result {
                let change_type = match event.kind {
                    notify::EventKind::Create(_) => Some(ChangeType::Created),
                    notify::EventKind::Modify(_) => Some(ChangeType::Modified),
                    notify::EventKind::Remove(_) => Some(ChangeType::Removed),
                    _ => None,
                };

                if let Some(ct) = change_type {
                    for path in event.paths {
                        self.pending.insert(path, (now, ct));
                    }
                }
            }
        }

        // Collect changes that have been stable for > DEBOUNCE_MS
        let mut ready = Vec::new();
        let mut still_pending = HashMap::new();

        for (path, (timestamp, change_type)) in self.pending.drain() {
            if now.duration_since(timestamp).as_millis() >= DEBOUNCE_MS {
                ready.push(FileChange { path, change_type });
            } else {
                still_pending.insert(path, (timestamp, change_type));
            }
        }

        self.pending = still_pending;
        ready
    }
}
