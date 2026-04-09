use std::path::PathBuf;

use crate::cli::SortBy;

#[derive(Debug)]
pub struct DirEntry {
    pub name: String,
    pub path: PathBuf,
    pub size: u64,
    pub file_count: u64,
    pub dir_count: u64,
    pub children: Vec<DirEntry>,
    pub is_dir: bool,
    pub error: Option<String>,
}

impl DirEntry {
    pub fn new(name: String, path: PathBuf, is_dir: bool) -> Self {
        Self {
            name,
            path,
            size: 0,
            file_count: 0,
            dir_count: 0,
            children: Vec::new(),
            is_dir,
            error: None,
        }
    }

    pub fn sort_children(&mut self, sort_by: SortBy) {
        match sort_by {
            SortBy::Size => self.children.sort_by(|a, b| b.size.cmp(&a.size)),
            SortBy::Name => self.children.sort_by(|a, b| a.name.cmp(&b.name)),
            SortBy::Count => self.children.sort_by(|a, b| {
                (b.file_count + b.dir_count).cmp(&(a.file_count + a.dir_count))
            }),
        }
        for child in &mut self.children {
            child.sort_children(sort_by);
        }
    }

    pub fn filter_min_size(&mut self, min_bytes: u64) {
        self.children.retain(|c| c.size >= min_bytes);
        for child in &mut self.children {
            child.filter_min_size(min_bytes);
        }
    }

    pub fn truncate_depth(&mut self, max_depth: usize) {
        if max_depth == 0 {
            self.children.clear();
        } else {
            for child in &mut self.children {
                child.truncate_depth(max_depth - 1);
            }
        }
    }
}
