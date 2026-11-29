//! The sidebar's folder tree: folders and Markdown files under a root,
//! read lazily when a folder is expanded.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

#[derive(Clone, Debug)]
pub struct Entry {
    pub path: PathBuf,
    pub name: String,
    pub is_dir: bool,
}

/// A visible row: an entry and its depth below the root.
#[derive(Clone, Debug)]
pub struct Row {
    pub entry: Entry,
    pub depth: usize,
    pub expanded: bool,
}

pub struct FileTree {
    pub root: PathBuf,
    expanded: HashSet<PathBuf>,
    cache: HashMap<PathBuf, Vec<Entry>>,
}

const SKIP: &[&str] = &["node_modules", "target", "__pycache__"];

fn is_note(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| matches!(e.to_ascii_lowercase().as_str(), "md" | "markdown" | "mdown" | "txt"))
}

impl FileTree {
    pub fn new(root: PathBuf) -> Self {
        Self {
            root,
            expanded: HashSet::new(),
            cache: HashMap::new(),
        }
    }

    pub fn root_name(&self) -> String {
        self.root
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| self.root.display().to_string())
    }

    fn children(&mut self, dir: &Path) -> &[Entry] {
        if !self.cache.contains_key(dir) {
            let mut entries: Vec<Entry> = std::fs::read_dir(dir)
                .into_iter()
                .flatten()
                .flatten()
                .filter_map(|e| {
                    let name = e.file_name().to_string_lossy().into_owned();
                    if name.starts_with('.') || SKIP.contains(&name.as_str()) {
                        return None;
                    }
                    let path = e.path();
                    let is_dir = e.file_type().ok()?.is_dir()
                        || (e.file_type().ok()?.is_symlink() && path.is_dir());
                    (is_dir || is_note(&path)).then_some(Entry { path, name, is_dir })
                })
                .collect();
            entries.sort_by(|a, b| {
                b.is_dir
                    .cmp(&a.is_dir)
                    .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
            });
            self.cache.insert(dir.to_path_buf(), entries);
        }
        &self.cache[dir]
    }

    /// The rows to show, folders expanded as the user left them.
    pub fn rows(&mut self) -> Vec<Row> {
        let mut rows = Vec::new();
        let root = self.root.clone();
        self.push_rows(&root, 0, &mut rows);
        rows
    }

    fn push_rows(&mut self, dir: &Path, depth: usize, rows: &mut Vec<Row>) {
        // A deep or looping tree (symlinks) is cut off rather than hanging.
        if depth > 24 || rows.len() > 20_000 {
            return;
        }
        let children = self.children(dir).to_vec();
        for entry in children {
            let expanded = entry.is_dir && self.expanded.contains(&entry.path);
            let path = entry.path.clone();
            rows.push(Row {
                entry,
                depth,
                expanded,
            });
            if expanded {
                self.push_rows(&path, depth + 1, rows);
            }
        }
    }

    pub fn toggle(&mut self, dir: &Path) {
        if !self.expanded.remove(dir) {
            self.expanded.insert(dir.to_path_buf());
        }
    }

    /// Expand every folder from the root down to `path`.
    pub fn reveal(&mut self, path: &Path) {
        let mut dir = path.parent();
        while let Some(d) = dir {
            if !d.starts_with(&self.root) || d == self.root {
                break;
            }
            self.expanded.insert(d.to_path_buf());
            dir = d.parent();
        }
    }

    /// Something under `path` changed on disk: forget the listing of its folder.
    pub fn invalidate(&mut self, path: &Path) {
        if let Some(parent) = path.parent() {
            self.cache.remove(parent);
        }
        self.cache.remove(path);
    }

    pub fn contains(&self, path: &Path) -> bool {
        path.starts_with(&self.root)
    }
}
