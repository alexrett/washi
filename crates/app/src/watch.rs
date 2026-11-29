//! File system watching (FSEvents on macOS): changed paths arrive on a
//! channel the workspace drains on the main thread.

use std::collections::HashSet;
use std::path::PathBuf;

use futures::channel::mpsc::{UnboundedReceiver, UnboundedSender, unbounded};
use notify::{EventKind, RecommendedWatcher, RecursiveMode, Watcher as _};

pub struct Watcher {
    inner: Option<RecommendedWatcher>,
    /// Watched paths and whether recursively.
    watched: HashSet<(PathBuf, bool)>,
}

impl Watcher {
    pub fn new() -> (Self, UnboundedReceiver<PathBuf>) {
        let (tx, rx): (UnboundedSender<PathBuf>, _) = unbounded();
        let inner = notify::recommended_watcher(move |res: notify::Result<notify::Event>| {
            let Ok(event) = res else { return };
            if matches!(event.kind, EventKind::Access(_)) {
                return;
            }
            for path in event.paths {
                let _ = tx.unbounded_send(path);
            }
        })
        .ok();
        (
            Self {
                inner,
                watched: HashSet::new(),
            },
            rx,
        )
    }

    /// Watch exactly these (path, recursive) pairs.
    pub fn set(&mut self, wanted: HashSet<(PathBuf, bool)>) {
        let Some(inner) = self.inner.as_mut() else { return };
        for (path, _) in self.watched.difference(&wanted) {
            let _ = inner.unwatch(path);
        }
        for (path, recursive) in wanted.difference(&self.watched) {
            let mode = if *recursive {
                RecursiveMode::Recursive
            } else {
                RecursiveMode::NonRecursive
            };
            let _ = inner.watch(path, mode);
        }
        self.watched = wanted;
    }
}
