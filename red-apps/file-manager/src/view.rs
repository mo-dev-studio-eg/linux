//! File View
//! 
//! File manager view components.

use super::model::{FileItem, FileType};
use serde::{Deserialize, Serialize};

/// View mode
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ViewMode {
    List,
    Grid,
    Icon,
}

impl Default for ViewMode {
    fn default() -> Self {
        Self::List
    }
}

/// Sort order
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SortOrder {
    Ascending,
    Descending,
}

impl Default for SortOrder {
    fn default() -> Self {
        Self::Ascending
    }
}

/// Sort by field
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SortBy {
    Name,
    Size,
    Modified,
    Type,
}

impl Default for SortBy {
    fn default() -> Self {
        Self::Name
    }
}

/// Directory view state
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DirectoryView {
    pub path: String,
    pub items: Vec<FileItem>,
    pub view_mode: ViewMode,
    pub sort_by: SortBy,
    pub sort_order: SortOrder,
    pub show_hidden: bool,
    pub selected_items: Vec<String>,
}

impl DirectoryView {
    /// Create a new directory view
    pub fn new(path: impl Into<String>) -> Self {
        Self {
            path: path.into(),
            items: Vec::new(),
            view_mode: ViewMode::List,
            sort_by: SortBy::Name,
            sort_order: SortOrder::Ascending,
            show_hidden: false,
            selected_items: Vec::new(),
        }
    }

    /// Set items
    pub fn set_items(&mut self, items: Vec<FileItem>) {
        self.items = self.filter_and_sort(items);
    }

    /// Filter and sort items
    fn filter_and_sort(&self, mut items: Vec<FileItem>) -> Vec<FileItem> {
        // Filter hidden files
        if !self.show_hidden {
            items.retain(|item| !item.hidden);
        }

        // Sort items
        items.sort_by(|a, b| {
            // Directories first
            let a_is_dir = a.is_dir();
            let b_is_dir = b.is_dir();
            
            if a_is_dir != b_is_dir {
                return if self.sort_order == SortOrder::Ascending {
                    b_is_dir.cmp(&a_is_dir)
                } else {
                    a_is_dir.cmp(&b_is_dir)
                };
            }

            let cmp = match self.sort_by {
                SortBy::Name => a.name.to_lowercase().cmp(&b.name.to_lowercase()),
                SortBy::Size => a.size.cmp(&b.size),
                SortBy::Modified => a.modified.cmp(&b.modified),
                SortBy::Type => a.extension().cmp(&b.extension()),
            };

            if self.sort_order == SortOrder::Descending {
                cmp.reverse()
            } else {
                cmp
            }
        });

        items
    }

    /// Get visible items
    pub fn visible_items(&self) -> Vec<&FileItem> {
        self.items.iter().collect()
    }

    /// Toggle selection
    pub fn toggle_selection(&mut self, item_name: &str) {
        if self.selected_items.contains(&item_name.to_string()) {
            self.selected_items.retain(|n| n != item_name);
        } else {
            self.selected_items.push(item_name.to_string());
        }
    }

    /// Select all
    pub fn select_all(&mut self) {
        self.selected_items = self.items.iter().map(|i| i.name.clone()).collect();
    }

    /// Clear selection
    pub fn clear_selection(&mut self) {
        self.selected_items.clear();
    }

    /// Get selected count
    pub fn selected_count(&self) -> usize {
        self.selected_items.len()
    }

    /// Check if item is selected
    pub fn is_selected(&self, item_name: &str) -> bool {
        self.selected_items.contains(&item_name.to_string())
    }

    /// Set view mode
    pub fn set_view_mode(&mut self, mode: ViewMode) {
        self.view_mode = mode;
    }

    /// Set sort options
    pub fn set_sort(&mut self, by: SortBy, order: SortOrder) {
        self.sort_by = by;
        self.sort_order = order;
        self.items = self.filter_and_sort(std::mem::take(&mut self.items));
    }

    /// Toggle show hidden
    pub fn toggle_hidden(&mut self) {
        self.show_hidden = !self.show_hidden;
    }

    /// Get directory count
    pub fn directory_count(&self) -> usize {
        self.items.iter().filter(|i| i.is_dir()).count()
    }

    /// Get file count
    pub fn file_count(&self) -> usize {
        self.items.iter().filter(|i| i.is_file()).count()
    }
}

/// Breadcrumb path
#[derive(Debug, Clone)]
pub struct BreadcrumbPath {
    pub segments: Vec<PathSegment>,
}

#[derive(Debug, Clone)]
pub struct PathSegment {
    pub name: String,
    pub path: String,
}

impl BreadcrumbPath {
    /// Create from path
    pub fn from_path(path: &str) -> Self {
        let mut segments = Vec::new();
        let mut current = String::new();

        for part in path.split('/').filter(|s| !s.is_empty()) {
            current.push('/');
            current.push_str(part);
            segments.push(PathSegment {
                name: part.to_string(),
                path: current.clone(),
            });
        }

        Self { segments }
    }

    /// Get parent path
    pub fn parent(&self) -> Option<&str> {
        self.segments.last().and_then(|s| {
            self.segments.iter()
                .rev()
                .nth(1)
                .map(|s| s.path.as_str())
        })
    }
}
