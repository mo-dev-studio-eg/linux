//! File Controller
//! 
//! File manager controller with operations.

use super::model::{FileItem, FileType};
use super::view::{DirectoryView, ViewMode, SortBy, SortOrder};
use flume::{Receiver, Sender};
use std::collections::HashMap;
use std::fs;
use std::path::Path;
use anyhow::Result;

/// File operation
#[derive(Debug, Clone)]
pub enum FileOperation {
    Copy { source: String, dest: String },
    Move { source: String, dest: String },
    Delete { path: String },
    Rename { old: String, new: String },
    CreateDir { path: String },
    CreateFile { path: String },
}

/// File controller event
#[derive(Debug, Clone)]
pub enum FileControllerEvent {
    Navigated { path: String },
    ItemSelected { path: String },
    OperationStarted { operation: FileOperation },
    OperationCompleted { operation: FileOperation },
    Error { message: String },
}

/// File controller
pub struct FileController {
    current_path: String,
    view: DirectoryView,
    history: Vec<String>,
    history_index: usize,
    clipboard: Vec<FileItem>,
    clipboard_operation: Option<ClipboardOperation>,
    event_sender: Sender<FileControllerEvent>,
    event_receiver: Receiver<FileControllerEvent>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClipboardOperation {
    Copy,
    Cut,
}

impl FileController {
    /// Create a new controller
    pub fn new() -> Self {
        let home = std::env::var("HOME").unwrap_or_else(|_| "/".to_string());
        let (tx, rx) = flume::unbounded();
        
        Self {
            current_path: home.clone(),
            view: DirectoryView::new(&home),
            history: vec![home.clone()],
            history_index: 0,
            clipboard: Vec::new(),
            clipboard_operation: None,
            event_sender: tx,
            event_receiver: rx,
        }
    }

    /// Navigate to path
    pub fn navigate_to(&mut self, path: &str) -> Result<()> {
        let path = shellexp::expand(path)?;
        let path = Path::new(&path);
        
        if !path.exists() {
            return Err(anyhow::anyhow!("Path does not exist: {}", path.display()));
        }

        if !path.is_dir() {
            return Err(anyhow::anyhow!("Path is not a directory: {}", path.display()));
        }

        // Update history
        self.history.truncate(self.history_index + 1);
        self.history.push(path.to_string_lossy().to_string());
        self.history_index = self.history.len() - 1;

        self.current_path = path.to_string_lossy().to_string();
        self.load_directory()?;
        
        let _ = self.event_sender.send(FileControllerEvent::Navigated {
            path: self.current_path.clone(),
        });
        
        Ok(())
    }

    /// Navigate to parent
    pub fn navigate_up(&mut self) -> Result<()> {
        let path = Path::new(&self.current_path);
        if let Some(parent) = path.parent() {
            self.navigate_to(&parent.to_string_lossy())
        } else {
            Ok(())
        }
    }

    /// Navigate back
    pub fn navigate_back(&mut self) -> Result<()> {
        if self.history_index > 0 {
            self.history_index -= 1;
            let path = &self.history[self.history_index];
            self.current_path = path.clone();
            self.load_directory()?;
        }
        Ok(())
    }

    /// Navigate forward
    pub fn navigate_forward(&mut self) -> Result<()> {
        if self.history_index < self.history.len() - 1 {
            self.history_index += 1;
            let path = &self.history[self.history_index];
            self.current_path = path.clone();
            self.load_directory()?;
        }
        Ok(())
    }

    /// Load directory contents
    pub fn load_directory(&mut self) -> Result<()> {
        let path = Path::new(&self.current_path);
        let mut items = Vec::new();

        let entries = fs::read_dir(path)?;
        for entry in entries.flatten() {
            if let Some(item) = FileItem::from_path(&entry.path()) {
                items.push(item);
            }
        }

        self.view.set_items(items);
        Ok(())
    }

    /// Get current path
    pub fn current_path(&self) -> &str {
        &self.current_path
    }

    /// Get view
    pub fn view(&self) -> &DirectoryView {
        &self.view
    }

    /// Set view mode
    pub fn set_view_mode(&mut self, mode: ViewMode) {
        self.view.set_view_mode(mode);
    }

    /// Set sort options
    pub fn set_sort(&mut self, by: SortBy, order: SortOrder) {
        self.view.set_sort(by, order);
    }

    /// Toggle hidden files
    pub fn toggle_hidden(&mut self) {
        self.view.toggle_hidden();
        let _ = self.load_directory();
    }

    /// Select item
    pub fn select_item(&mut self, item_name: &str) {
        self.view.toggle_selection(item_name);
        let _ = self.event_sender.send(FileControllerEvent::ItemSelected {
            path: item_name.to_string(),
        });
    }

    /// Create directory
    pub fn create_directory(&self, name: &str) -> Result<()> {
        let path = Path::new(&self.current_path).join(name);
        fs::create_dir(&path)?;
        tracing::info!("Created directory: {}", path.display());
        Ok(())
    }

    /// Create file
    pub fn create_file(&self, name: &str) -> Result<()> {
        let path = Path::new(&self.current_path).join(name);
        fs::write(&path, "")?;
        tracing::info!("Created file: {}", path.display());
        Ok(())
    }

    /// Delete item
    pub fn delete(&self, name: &str) -> Result<()> {
        let path = Path::new(&self.current_path).join(name);
        
        if path.is_dir() {
            fs::remove_dir_all(&path)?;
        } else {
            fs::remove_file(&path)?;
        }
        
        tracing::info!("Deleted: {}", path.display());
        Ok(())
    }

    /// Rename item
    pub fn rename(&self, old_name: &str, new_name: &str) -> Result<()> {
        let old_path = Path::new(&self.current_path).join(old_name);
        let new_path = Path::new(&self.current_path).join(new_name);
        
        fs::rename(&old_path, &new_path)?;
        tracing::info!("Renamed: {} -> {}", old_path.display(), new_path.display());
        Ok(())
    }

    /// Copy to clipboard
    pub fn copy_to_clipboard(&mut self, names: Vec<String>) {
        self.clipboard.clear();
        self.clipboard_operation = Some(ClipboardOperation::Copy);
        
        for name in names {
            let path = Path::new(&self.current_path).join(&name);
            if let Some(item) = FileItem::from_path(&path) {
                self.clipboard.push(item);
            }
        }
    }

    /// Cut to clipboard
    pub fn cut_to_clipboard(&mut self, names: Vec<String>) {
        self.copy_to_clipboard(names);
        self.clipboard_operation = Some(ClipboardOperation::Cut);
    }

    /// Paste from clipboard
    pub fn paste(&self) -> Result<()> {
        if self.clipboard.is_empty() {
            return Ok(());
        }

        for item in &self.clipboard {
            let dest = Path::new(&self.current_path).join(&item.name);
            
            match self.clipboard_operation {
                Some(ClipboardOperation::Copy) => {
                    if item.is_dir() {
                        copy_dir(&item.path, &dest)?;
                    } else {
                        fs::copy(&item.path, &dest)?;
                    }
                }
                Some(ClipboardOperation::Cut) => {
                    fs::rename(&item.path, &dest)?;
                }
                None => {}
            }
        }

        tracing::info!("Pasted {} items", self.clipboard.len());
        Ok(())
    }

    /// Check if can navigate back
    pub fn can_go_back(&self) -> bool {
        self.history_index > 0
    }

    /// Check if can navigate forward
    pub fn can_go_forward(&self) -> bool {
        self.history_index < self.history.len() - 1
    }

    /// Get event receiver
    pub fn event_receiver(&self) -> Receiver<FileControllerEvent> {
        self.event_receiver.clone()
    }
}

impl Default for FileController {
    fn default() -> Self {
        Self::new()
    }
}

/// Copy directory recursively
fn copy_dir(src: &Path, dst: &Path) -> Result<()> {
    fs::create_dir_all(dst)?;
    
    for entry in fs::read_dir(src)? {
        let entry = entry?;
        let ty = entry.file_type()?;
        let src_path = entry.path();
        let dst_path = dst.join(entry.file_name());
        
        if ty.is_dir() {
            copy_dir(&src_path, &dst_path)?;
        } else {
            fs::copy(&src_path, &dst_path)?;
        }
    }
    
    Ok(())
}

/// Simple shell expansion (just handles ~ for home)
fn shellexp(path: &str) -> Result<String> {
    if path.starts_with('~') {
        let home = std::env::var("HOME").unwrap_or_default();
        Ok(format!("{}{}", home, &path[1..]))
    } else {
        Ok(path.to_string())
    }
}
