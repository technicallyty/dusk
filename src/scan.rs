use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

use crate::tree::DirEntry;

pub struct ScanStats {
    pub file_count: u64,
    pub dir_count: u64,
    pub error_count: u64,
}

/// Scan a directory tree and return a DirEntry tree with sizes aggregated.
/// Uses jwalk for parallel traversal, then builds the tree bottom-up.
pub fn scan(root: &Path, apparent: bool) -> (DirEntry, ScanStats) {
    let root = root.canonicalize().unwrap_or_else(|_| root.to_path_buf());
    let mut error_count: u64 = 0;
    let mut total_files: u64 = 0;

    // Phase 1: Walk and collect per-directory info
    // For each directory, store: own file sizes sum, direct child file entries, direct child dir names
    let mut dir_own_file_size: HashMap<PathBuf, u64> = HashMap::new();
    let mut dir_own_file_count: HashMap<PathBuf, u64> = HashMap::new();
    let mut dir_child_files: HashMap<PathBuf, Vec<(String, u64)>> = HashMap::new();
    let mut dir_children: HashMap<PathBuf, Vec<PathBuf>> = HashMap::new();
    let mut all_dirs: Vec<PathBuf> = vec![root.clone()];

    for entry in jwalk::WalkDir::new(&root).skip_hidden(false).follow_links(false) {
        match entry {
            Ok(entry) => {
                let path = entry.path();
                let is_dir = entry.file_type().is_dir();

                if is_dir {
                    if path != root {
                        all_dirs.push(path.clone());
                        if let Some(parent) = path.parent() {
                            dir_children
                                .entry(parent.to_path_buf())
                                .or_default()
                                .push(path.clone());
                        }
                    }
                } else {
                    total_files += 1;
                    let size = if apparent {
                        entry.metadata().map(|m| m.len()).unwrap_or(0)
                    } else {
                        file_disk_size(&path)
                    };

                    if let Some(parent) = path.parent() {
                        let parent_buf = parent.to_path_buf();
                        *dir_own_file_size.entry(parent_buf.clone()).or_insert(0) += size;
                        *dir_own_file_count.entry(parent_buf.clone()).or_insert(0) += 1;

                        let name = path
                            .file_name()
                            .map(|n| n.to_string_lossy().to_string())
                            .unwrap_or_default();
                        dir_child_files
                            .entry(parent_buf)
                            .or_default()
                            .push((name, size));
                    }
                }
            }
            Err(_) => {
                error_count += 1;
            }
        }
    }

    // Phase 2: Build tree bottom-up by sorting dirs deepest-first
    all_dirs.sort_by(|a, b| b.components().count().cmp(&a.components().count()));

    // Aggregated total sizes (own files + all descendant files)
    let mut total_sizes: HashMap<PathBuf, u64> = HashMap::new();
    let mut total_file_counts: HashMap<PathBuf, u64> = HashMap::new();
    let mut total_dir_counts: HashMap<PathBuf, u64> = HashMap::new();

    for dir in &all_dirs {
        let own_size = dir_own_file_size.get(dir).copied().unwrap_or(0);
        let own_files = dir_own_file_count.get(dir).copied().unwrap_or(0);

        // Sum children's totals
        let mut child_size_sum: u64 = 0;
        let mut child_file_sum: u64 = 0;
        let mut child_dir_sum: u64 = 0;

        if let Some(children) = dir_children.get(dir) {
            for child in children {
                child_size_sum += total_sizes.get(child).copied().unwrap_or(0);
                child_file_sum += total_file_counts.get(child).copied().unwrap_or(0);
                child_dir_sum += total_dir_counts.get(child).copied().unwrap_or(0);
            }
            child_dir_sum += children.len() as u64;
        }

        total_sizes.insert(dir.clone(), own_size + child_size_sum);
        total_file_counts.insert(dir.clone(), own_files + child_file_sum);
        total_dir_counts.insert(dir.clone(), child_dir_sum);
    }

    // Phase 3: Build DirEntry tree recursively
    let root_entry = build_entry(
        &root,
        &total_sizes,
        &total_file_counts,
        &total_dir_counts,
        &dir_children,
        &dir_child_files,
    );

    let stats = ScanStats {
        file_count: total_files,
        dir_count: all_dirs.len() as u64 - 1, // exclude root
        error_count,
    };

    (root_entry, stats)
}

fn build_entry(
    path: &Path,
    sizes: &HashMap<PathBuf, u64>,
    file_counts: &HashMap<PathBuf, u64>,
    dir_counts: &HashMap<PathBuf, u64>,
    children_map: &HashMap<PathBuf, Vec<PathBuf>>,
    child_files: &HashMap<PathBuf, Vec<(String, u64)>>,
) -> DirEntry {
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| path.to_string_lossy().to_string());

    let mut entry = DirEntry::new(name, path.to_path_buf(), true);
    entry.size = sizes.get(path).copied().unwrap_or(0);
    entry.file_count = file_counts.get(path).copied().unwrap_or(0);
    entry.dir_count = dir_counts.get(path).copied().unwrap_or(0);

    // Add child directories
    if let Some(child_dirs) = children_map.get(path) {
        for child_path in child_dirs {
            let child = build_entry(child_path, sizes, file_counts, dir_counts, children_map, child_files);
            entry.children.push(child);
        }
    }

    // Add child files
    if let Some(files) = child_files.get(path) {
        for (fname, fsize) in files {
            let mut file_entry = DirEntry::new(fname.clone(), path.join(fname), false);
            file_entry.size = *fsize;
            file_entry.file_count = 1;
            entry.children.push(file_entry);
        }
    }

    entry
}

fn file_disk_size(path: &Path) -> u64 {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        if let Ok(meta) = fs::metadata(path) {
            return meta.blocks() * 512;
        }
    }
    fs::metadata(path).map(|m| m.len()).unwrap_or(0)
}
